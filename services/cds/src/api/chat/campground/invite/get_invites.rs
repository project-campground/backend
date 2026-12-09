use campground_lexicon::chat::campground::invite::{
    CampsiteInviteViewCampsite, GetCampsiteInvitesOutput,
};
use cds_schema::{
    models::cds::{Actor, CampsiteInvite, Profile},
    schema::cds::{campsite_invite, profile},
};
use diesel::{ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    api::chat::campground::query::CampsiteItemListQuery,
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
    },
    views::invites::campsite_invite_view_campsite,
    xrpc::{campsite::CampsiteInfo, error::Result},
};

#[get("/xrpc/chat.campground.invite.getInvites?<queries..>")]
pub async fn get_invites<'a>(
    auth: CampsiteInfo<'_>,
    queries: CampsiteItemListQuery<'a>,
) -> Result<Json<GetCampsiteInvitesOutput>> {
    let CampsiteItemListQuery {
        limit,
        offset,
        campsite_id,
    } = queries;

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_INVITES))?
    );

    let mut conn = establish_connection().unwrap();
    let invites = campsite_invite::table
        .filter(campsite_invite::campsite.eq(campsite_id))
        .order_by(campsite_invite::created_at.desc())
        .limit(limit)
        .offset(offset)
        .inner_join(
            crate::schema::cds::actor::table
                .on(crate::schema::cds::actor::did.eq(campsite_invite::created_by)),
        )
        .left_join(profile::table.on(profile::actor.eq(campsite_invite::created_by)))
        .load::<(CampsiteInvite, Actor, Option<Profile>)>(&mut conn)
        .map_err(handle_select_first_error)?
        .iter()
        .map(|x| campsite_invite_view_campsite(&x.0, x.2.as_ref(), &x.1))
        .collect::<Vec<CampsiteInviteViewCampsite>>();

    return Ok(Json(GetCampsiteInvitesOutput { invites }));
}
