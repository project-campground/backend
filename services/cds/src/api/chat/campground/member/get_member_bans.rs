use campground_lexicon::chat::campground::member::GetMemberBansOutput;
use cds_schema::{
    models::cds::{Actor, CampsiteBan, Profile},
    schema::cds::{self, member_ban},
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
    views::members::member_ban_view,
    xrpc::{campsite::CampsiteInfo, error::Result},
};

#[get("/xrpc/chat.campground.member.getMemberBans?<queries..>")]
pub async fn get_member_bans<'a>(
    auth: CampsiteInfo<'_>,
    queries: CampsiteItemListQuery<'a>,
) -> Result<Json<GetMemberBansOutput>> {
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
                .has_permissions(PermissionFlag::BAN_MEMBERS))?
    );

    let mut conn = establish_connection().unwrap();

    let member_bans = member_ban::table
        .filter(member_ban::campsite.eq(campsite_id))
        .limit(limit)
        .offset(offset)
        .left_join(cds::profile::table.on(cds::profile::actor.eq(member_ban::target)))
        .inner_join(cds::actor::table.on(cds::actor::did.eq(member_ban::target)))
        .load::<(CampsiteBan, Option<Profile>, Actor)>(&mut conn)
        .map_err(handle_select_first_error)?
        .iter()
        .map(|x| member_ban_view(&x.0, x.1.as_ref(), &x.2))
        .collect();

    Ok(Json(GetMemberBansOutput { member_bans }))
}
