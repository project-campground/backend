use campground_lexicon::chat::campground::member::MemberBanView;
use cds_schema::{
    models::cds::{Actor, CampsiteBan, Profile},
    schema::cds::{self, member_ban},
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
    views::members::member_ban_view,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.member.getMemberBans?<query..>")]
pub async fn get_member_bans<'a>(
    auth: Authorization<'a>,
    query: CampsiteItemListQuery<'a>,
) -> Result<Json<Vec<MemberBanView>>> {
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
                .has_permissions(PermissionFlag::BAN_MEMBERS))?
    );

    let mut conn = establish_connection().unwrap();

    let member_bans = member_ban::table
        .filter(member_ban::campsite.eq(&campsite.id))
        .limit(limit)
        .offset(offset)
        .left_join(cds::profile::table.on(cds::profile::actor.eq(member_ban::target)))
        .inner_join(cds::actor::table.on(cds::actor::did.eq(member_ban::target)))
        .load::<(CampsiteBan, Option<Profile>, Actor)>(&mut conn)?
        .iter()
        .map(|(member_ban, profile, actor)| member_ban_view(&member_ban, profile.as_ref(), &actor))
        .collect();

    Ok(Json(member_bans))
}
