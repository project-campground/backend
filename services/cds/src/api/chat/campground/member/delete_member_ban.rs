use campground_lexicon::chat::campground::member::MemberBanView;
use cds_schema::{
    models::cds::{Actor, CampsiteBan, Profile},
    schema::cds::{self, member_ban},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    realtime::data::ReactiveSubject,
    types::{campsite::HasCampsiteReference, member::MemberReferenceQuery},
    views::members::member_ban_view,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[post("/xrpc/chat.campground.member.deleteMemberBan?<query..>")]
pub async fn delete_member_ban<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: MemberReferenceQuery<'a>,
) -> Result<Json<MemberBanView>> {
    if query.actor == auth.actor_did {
        return Err(XRPCError::Forbidden(
            "Member cannot delete ban from themselves".to_string(),
        ));
    }

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::CREATE_INVITES))?
    );

    let mut conn = establish_connection().unwrap();

    let (member_ban, target_actor, profile) = member_ban::table
        .filter(
            member_ban::campsite
                .eq(&campsite.id)
                .and(member_ban::target.eq(query.actor)),
        )
        .inner_join(cds::actor::table.on(cds::actor::did.eq(member_ban::target)))
        .left_join(cds::profile::table.on(cds::profile::actor.eq(member_ban::target)))
        .first::<(CampsiteBan, Actor, Option<Profile>)>(&mut conn)
        .map_err(handle_select_first_error)?;

    diesel::delete(member_ban::table)
        .filter(
            member_ban::campsite
                .eq(&campsite.id)
                .and(member_ban::target.eq(query.actor)),
        )
        .execute(&mut conn)
        .map_err(handle_select_first_error)?;

    let view = member_ban_view(&member_ban, profile.as_ref(), &target_actor);

    event_next_campsite(
        event_subject,
        &campsite.id,
        PermissionFlag::BAN_MEMBERS,
        "MemberBanDeleted",
        &view,
    );

    Ok(Json(view))
}
