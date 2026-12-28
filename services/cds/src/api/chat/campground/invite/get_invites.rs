use campground_lexicon::chat::campground::invite::CampsiteInviteViewCampsite;
use cds_schema::{
    models::cds::{Actor, CampsiteInvite, Profile},
    schema::cds::{actor, campsite_invite, profile},
};
use diesel::{ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable},
    },
    types::campsite::{CampsiteItemListQuery, HasCampsiteReference},
    views::invites::campsite_invite_view_campsite,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.invite.getInvites?<query..>")]
pub async fn get_invites<'a>(
    auth: Authorization<'_>,
    query: CampsiteItemListQuery<'a>,
) -> Result<Json<Vec<CampsiteInviteViewCampsite>>> {
    let CampsiteItemListQuery {
        limit,
        offset,
        campsite_id: _,
    } = query;

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_INVITES))?
    );

    let mut conn = establish_connection().unwrap();
    let invites = campsite_invite::table
        .filter(campsite_invite::campsite.eq(&campsite.id))
        .order_by(campsite_invite::created_at.desc())
        .limit(limit)
        .offset(offset)
        .inner_join(actor::table.on(actor::did.eq(campsite_invite::created_by)))
        .left_join(profile::table.on(profile::actor.eq(campsite_invite::created_by)))
        .load::<(CampsiteInvite, Actor, Option<Profile>)>(&mut conn)?
        .iter()
        .map(|(campsite, actor, profile)| {
            campsite_invite_view_campsite(&campsite, profile.as_ref(), &actor)
        })
        .collect::<Vec<CampsiteInviteViewCampsite>>();

    return Ok(Json(invites));
}
