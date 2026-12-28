use campground_lexicon::chat::campground::invite::CampsiteInviteViewCampsite;
use cds_schema::{
    models::cds::{Actor, CampsiteInvite, Profile},
    schema::cds::{campsite_invite, profile},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    realtime::data::ReactiveSubject,
    types::{campsite::HasCampsiteReference, invite::InviteReferenceQuery},
    views::invites::campsite_invite_view_campsite,
    xrpc::{auth::Authorization, error::Result},
};

#[post("/xrpc/chat.campground.invite.deleteInvite?<query..>")]
pub async fn delete_invite<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: InviteReferenceQuery<'a>,
) -> Result<Json<CampsiteInviteViewCampsite>> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_INVITES))?
    );

    let mut conn = establish_connection().unwrap();

    let (invite, author_actor, author_profile) = &campsite_invite::table
        .filter(
            campsite_invite::id
                .eq(query.invite_id)
                .and(campsite_invite::campsite.eq(&campsite.id)),
        )
        .inner_join(
            crate::schema::cds::actor::table
                .on(crate::schema::cds::actor::did.eq(campsite_invite::created_by)),
        )
        .left_join(profile::table.on(profile::actor.eq(campsite_invite::created_by)))
        .first::<(CampsiteInvite, Actor, Option<Profile>)>(&mut conn)?;

    diesel::delete(campsite_invite::table)
        .filter(campsite_invite::id.eq(invite.id.clone()))
        .execute(&mut conn)
        .map_err(handle_all_db_errors)?;

    let view = campsite_invite_view_campsite(&invite, author_profile.as_ref(), &author_actor);

    event_next_campsite(
        event_subject,
        &campsite.id,
        PermissionFlag::MANAGE_INVITES,
        "InviteDeleted",
        &view,
    );

    return Ok(Json(view));
}
