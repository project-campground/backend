use campground_lexicon::chat::campground::member::MemberViewDetailed;
use cds_schema::{models::cds::CampsiteMember, schema::cds::campsite_member};
use diesel::{BoolExpressionMethods, ExpressionMethods, RunQueryDsl};
use rocket::serde::json::Json;
use serde::Deserialize;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
    },
    types::{
        campsite::HasCampsiteReference,
        member::{HasMemberReference, MemberReferenceQuery},
    },
    views::members::member_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct UpdateMemberBody {
    nickname: String,
}

#[post("/xrpc/chat.campground.member.updateMember?<query..>", data = "<body>")]
pub async fn update_member<'a>(
    auth: Authorization<'a>,
    query: MemberReferenceQuery<'a>,
    body: Json<UpdateMemberBody>,
) -> Result<Json<MemberViewDetailed>> {
    let mut conn = establish_connection().unwrap();

    let (campsite, member) = query.campsite_membership(&auth)?;
    let modifying_self = auth.actor_did == query.actor;

    let required_permission = if modifying_self {
        PermissionFlag::MANAGE_SELF_IDENTITY
    } else {
        PermissionFlag::MANAGE_OTHERS_IDENTITY
    };

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(required_permission))?
    );

    let (_, target_profile, target_actor) = if modifying_self {
        let (actor, profile) = auth.profile()?;
        (member, profile, actor)
    } else {
        query.member()?
    };

    let updated_members = diesel::update(campsite_member::table)
        .filter(
            campsite_member::campsite
                .eq(&campsite.id)
                .and(campsite_member::actor.eq(&target_actor.did)),
        )
        .set((
            // Stuff changed
            campsite_member::nickname.eq(&body.nickname),
        ))
        .load::<CampsiteMember>(&mut conn)
        .map_err(handle_select_first_error)?;

    let updated_member = updated_members.first().unwrap();

    return Ok(Json(member_view_detailed(
        &updated_member,
        target_profile.as_ref(),
        &target_actor,
    )));
}
