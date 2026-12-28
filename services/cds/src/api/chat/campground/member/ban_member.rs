use atproto_identity::storage_lru::LruDidDocumentStorage;
use campground_lexicon::chat::campground::member::MemberBanView;
use cds_schema::{
    models::cds::{Actor, Campsite, CampsiteBan, CampsiteMember, Profile},
    schema::cds::{self, campsite_member, profile},
};
use chrono::Utc;
use diesel::{
    BoolExpressionMethods, Connection, ExpressionMethods, JoinOnDsl, OptionalExtension, QueryDsl,
    RunQueryDsl,
};
use reqwest::Client;
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    api::chat::campground::member::remove_member::{
        ensure_user_isnt_higher, remove_campsite_member,
    },
    database::{DbConnection, actors::get_actor, establish_connection},
    expect_permission,
    helpers::{
        api::{handle_all_db_errors, handle_select_first_error},
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    realtime::data::ReactiveSubject,
    types::{campsite::HasCampsiteReference, member::MemberReferenceQuery},
    validate_length,
    views::members::member_ban_view,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde")]
pub struct CreateBanBody<'a> {
    reason: Option<&'a str>,
}

#[post("/xrpc/chat.campground.member.banMember?<query..>", data = "<body>")]
pub async fn ban_member<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    client: &State<Client>,
    did_document_storage: &State<LruDidDocumentStorage>,
    query: MemberReferenceQuery<'a>,
    body: Json<CreateBanBody<'a>>,
) -> Result<Json<MemberBanView>> {
    if query.actor == auth.actor_did {
        return Err(XRPCError::Forbidden(
            "Member cannot ban themselves".to_string(),
        ));
    }

    let CreateBanBody { reason } = &body.into_inner();

    validate_length! {
        reason? in ..200
    }

    let (campsite, executor_member) = query.campsite_membership(&auth)?;
    let (executor_actor, _) = auth.profile()?;

    expect_permission!(
        PermissionCheck::member(&executor_member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_CAMPSITE))?
    );

    let target_actor = &get_actor(client, did_document_storage, query.actor)
        .await
        .map_err(|_| XRPCError::NotFound)?;

    let mut conn = establish_connection().unwrap();

    conn.transaction(|conn| {
        let target = campsite_member::table
            .filter(
                campsite_member::actor
                    .eq(&target_actor.did)
                    .and(campsite_member::campsite.eq(query.campsite_id)),
            )
            .left_join(profile::table.on(campsite_member::actor.eq(profile::actor)))
            .first::<(CampsiteMember, Option<Profile>)>(conn)
            .optional()?;

        if let Some((target_member, target_profile)) = target {
            return try_ban_existing_member(
                conn,
                event_subject,
                &campsite,
                &executor_actor,
                &executor_member,
                query,
                &target_actor,
                target_profile.as_ref(),
                &target_member,
                reason.clone(),
            );
        }

        return add_ban(
            conn,
            event_subject,
            &campsite,
            &executor_actor,
            target_actor,
            None,
            reason.clone(),
        );
    })
}

fn try_ban_existing_member<'a>(
    conn: &mut DbConnection,
    event_subject: &State<ReactiveSubject>,
    campsite: &Campsite,
    executor_actor: &Actor,
    executor_member: &CampsiteMember,
    query: MemberReferenceQuery<'a>,
    target_actor: &Actor,
    target_profile: Option<&Profile>,
    target_member: &CampsiteMember,
    reason: Option<&'a str>,
) -> Result<Json<MemberBanView>> {
    if target_actor.did == campsite.owner {
        return Err(XRPCError::Forbidden(
            "Cannot ban campsite owner".to_string(),
        ));
    }

    let all_roles = query.roles()?;

    ensure_user_isnt_higher(
        campsite.owner == executor_actor.did,
        &mut all_roles.clone(),
        &target_member.roles,
        executor_member.roles.clone(),
    )?;

    conn.transaction(|conn| {
        remove_campsite_member(
            conn,
            event_subject,
            &campsite.id,
            &target_member,
            target_profile,
            &target_actor,
        )
    })
    .map_err(handle_all_db_errors)?;

    add_ban(
        conn,
        event_subject,
        &campsite,
        executor_actor,
        target_actor,
        target_profile,
        reason.clone(),
    )
}

fn add_ban<'a>(
    conn: &mut DbConnection,
    event_subject: &State<ReactiveSubject>,
    campsite: &Campsite,
    executor: &Actor,
    target_actor: &Actor,
    target_profile: Option<&Profile>,
    reason: Option<&'a str>,
) -> Result<Json<MemberBanView>, XRPCError> {
    let current_date = Utc::now().naive_utc();
    let ban = &diesel::insert_into(cds::member_ban::table)
        .values(CampsiteBan {
            target: target_actor.did.clone(),
            campsite: campsite.id.clone(),
            reason: reason.map(str::to_string),
            created_at: current_date,
            created_by: executor.did.clone(),
            updated_at: current_date,
            updated_by: executor.did.clone(),
        })
        .load::<CampsiteBan>(conn)
        .map_err(handle_select_first_error)?;

    let ban = ban.first().unwrap();
    let view = member_ban_view(ban, target_profile, target_actor);

    event_next_campsite(
        event_subject,
        &campsite.id,
        PermissionFlag::BAN_MEMBERS,
        "MemberBanCreated",
        &view,
    );

    Ok(Json(view))
}
