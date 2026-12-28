use campground_lexicon::chat::campground::member::CampsiteLeftOutput;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile, Role},
    schema::cds::{self, actor, campsite_member, profile},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use diesel::{Connection, pg::expression::dsl::array_remove};
use rocket::State;
use uuid::Uuid;

use crate::{
    database::{DbConnection, establish_connection},
    expect_permission,
    helpers::{
        api::{handle_all_db_errors, handle_select_first_error},
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::{event_next, event_next_campsite},
    },
    realtime::data::{ReactiveSubject, ReactiveSubjectData},
    types::{
        campsite::{CampsiteReferenceQuery, HasCampsiteReference},
        member::MemberReferenceQuery,
    },
    views::members::member_view_basic,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[post("/xrpc/chat.campground.member.removeMember?<query..>")]
pub async fn remove_member<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: MemberReferenceQuery<'a>,
) -> Result<()> {
    if query.actor == "" || query.actor == auth.actor_did {
        return remove_self(
            auth,
            event_subject,
            CampsiteReferenceQuery {
                campsite_id: query.campsite_id,
            },
        )
        .await;
    }

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::KICK_MEMBERS))?
    );

    let all_roles = query.roles()?;

    let mut conn = establish_connection().unwrap();

    let (target_member, target_actor, target_profile) = campsite_member::table
        .filter(
            campsite_member::campsite
                .eq(&campsite.id)
                .and(campsite_member::actor.eq(&auth.actor_did)),
        )
        .inner_join(actor::table.on(actor::did.eq(campsite_member::actor)))
        .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
        .first::<(CampsiteMember, Actor, Option<Profile>)>(&mut conn)
        .map_err(handle_select_first_error)?;

    ensure_user_isnt_higher(
        campsite.owner == auth.actor_did,
        &mut all_roles.clone(),
        &target_member.roles,
        member.roles.clone(),
    )?;

    conn.transaction(|conn| {
        remove_campsite_member(
            conn,
            event_subject,
            &campsite.id,
            &target_member,
            target_profile.as_ref(),
            &target_actor,
        )
    })
    .map_err(handle_all_db_errors)?;

    Ok(())
}

#[post("/xrpc/chat.campground.member.removeMember?<query..>")]
pub async fn remove_self<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: CampsiteReferenceQuery<'a>,
) -> Result<()> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    if campsite.owner == auth.actor_did {
        return Err(XRPCError::Forbidden(
            "Owner cannot leave the server without deleting it".to_string(),
        ));
    }

    let (actor, profile) = auth.profile()?;

    let mut conn = establish_connection().unwrap();

    conn.transaction(|conn| {
        remove_campsite_member(
            conn,
            event_subject,
            &campsite.id,
            &member,
            profile.as_ref(),
            &actor,
        )
    })?;

    Ok(())
}

pub fn remove_campsite_member(
    conn: &mut DbConnection,
    event_subject: &State<ReactiveSubject>,
    campsite_id: &str,
    target_member: &CampsiteMember,
    target_profile: Option<&Profile>,
    target_actor: &Actor,
) -> Result<(), diesel::result::Error> {
    diesel::delete(campsite_member::table)
        .filter(
            campsite_member::campsite
                .eq(campsite_id)
                .and(campsite_member::actor.eq(&target_actor.did)),
        )
        .execute(conn)?;

    diesel::update(cds::actor::table)
        .filter(cds::actor::did.eq(&target_actor.did))
        .set(cds::actor::campsites.eq(array_remove(cds::actor::campsites, campsite_id)))
        .execute(conn)?;

    diesel::update(cds::campsite::table)
        .filter(cds::campsite::id.eq(campsite_id))
        .set(cds::campsite::members.eq(array_remove(cds::campsite::members, &target_actor.did)))
        .execute(conn)?;

    event_next_campsite(
        event_subject,
        &target_member.campsite,
        0,
        "MemberRemoved",
        &member_view_basic(target_member, target_profile, target_actor),
    );
    event_next(
        event_subject,
        "CampsiteLeft",
        &CampsiteLeftOutput {
            id: campsite_id.to_string(),
        },
        |binary| ReactiveSubjectData::CampsiteRemoved {
            campsite_id: campsite_id.to_string(),
            to_actor: target_member.actor.clone(),
            binary,
        },
    );

    Ok(())
}

pub fn ensure_user_isnt_higher(
    is_owner: bool,
    all_roles: &mut Vec<Role>,
    target_roles: &Vec<Option<Uuid>>,
    executor_roles: Vec<Option<Uuid>>,
) -> Result<(), XRPCError> {
    if is_owner {
        return Ok(());
    }

    all_roles.sort_by(|a, b| a.priority.cmp(&b.priority));

    let executor_highest_role = all_roles
        .iter()
        .find(|x| executor_roles.contains(&Some(x.id)));
    let target_highest_role = all_roles
        .iter()
        .find(|x| target_roles.contains(&Some(x.id)));

    return if executor_highest_role.map_or(true, |executor_role| {
        target_highest_role.map_or(false, |target_role| {
            executor_role.priority <= target_role.priority
        })
    }) {
        Err(XRPCError::Forbidden("Cannot remove target member that has role higher or the same priority as the executing member".to_string()))
    } else {
        Ok(())
    };
}
