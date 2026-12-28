use campground_lexicon::chat::campground::member::MemberViewDetailed;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile},
    schema::cds::{actor, campsite_member, profile},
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
    views::members::member_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.member.getMembersDetailed?<query..>")]
pub async fn get_members_detailed<'a>(
    auth: Authorization<'a>,
    query: CampsiteItemListQuery<'a>,
) -> Result<Json<Vec<MemberViewDetailed>>> {
    let CampsiteItemListQuery {
        limit,
        offset,
        campsite_id: _,
    } = query;

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission.fetch_roles().has_any_permissions(
                PermissionFlag::BAN_MEMBERS
                    | PermissionFlag::KICK_MEMBERS
                    | PermissionFlag::GIVE_ROLES
                    | PermissionFlag::MUTE_MEMBERS
            ))?
    );

    let mut conn = establish_connection().unwrap();

    let members = campsite_member::table
        .filter(campsite_member::campsite.eq(&campsite.id))
        .limit(limit)
        .offset(offset)
        .inner_join(actor::table.on(actor::did.eq(campsite_member::actor)))
        .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
        .load::<(CampsiteMember, Actor, Option<Profile>)>(&mut conn)?
        .iter()
        .map(|(member, actor, profile)| member_view_detailed(&member, profile.as_ref(), &actor))
        .collect::<Vec<MemberViewDetailed>>();

    return Ok(Json(members));
}
