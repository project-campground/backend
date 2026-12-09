use campground_lexicon::chat::campground::member::{GetMembersOutput, MemberViewDetailed};
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile},
    schema::cds::{campsite_member, profile},
};
use diesel::{ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    api::chat::campground::query::CampsiteItemListQuery,
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
    },
    views::members::member_view_detailed,
    xrpc::{campsite::CampsiteInfo, error::Result},
};

#[get("/xrpc/chat.campground.member.getMembersDetailed?<queries..>")]
pub async fn get_members_detailed<'a>(
    auth: CampsiteInfo<'_>,
    queries: CampsiteItemListQuery<'a>,
) -> Result<Json<GetMembersOutput<MemberViewDetailed>>> {
    let CampsiteItemListQuery {
        limit,
        offset,
        campsite_id,
    } = queries;

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| permission.fetch_roles().has_any_permissions(
                PermissionFlag::BAN_MEMBERS
                    | PermissionFlag::KICK_MEMBERS
                    | PermissionFlag::GIVE_ROLES
                    | PermissionFlag::MUTE_MEMBERS
            ))?
    );

    let mut conn = establish_connection().unwrap();

    let members = crate::schema::cds::campsite_member::table
        .filter(crate::schema::cds::campsite_member::campsite.eq(campsite_id))
        .limit(limit)
        .offset(offset)
        .inner_join(
            crate::schema::cds::actor::table
                .on(crate::schema::cds::actor::did.eq(campsite_member::actor)),
        )
        .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
        .load::<(CampsiteMember, Actor, Option<Profile>)>(&mut conn)
        .map_err(handle_all_db_errors)?
        .iter()
        .map(|a| member_view_detailed(&a.0, a.2.as_ref(), &a.1))
        .collect::<Vec<MemberViewDetailed>>();

    return Ok(Json(GetMembersOutput::<MemberViewDetailed> { members }));
}
