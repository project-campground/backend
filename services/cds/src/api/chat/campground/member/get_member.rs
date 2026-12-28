use campground_lexicon::chat::campground::member::MemberViewDetailed;
use rocket::serde::json::Json;

use crate::{
    types::{
        campsite::HasCampsiteReference,
        member::{HasMemberReference, MemberReferenceQuery},
    },
    views::members::member_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.member.getMember?<query..>")]
pub async fn get_member<'a>(
    auth: Authorization<'a>,
    query: MemberReferenceQuery<'a>,
) -> Result<Json<MemberViewDetailed>> {
    query.campsite_membership(&auth)?;

    let (target_member, target_profile, target_actor) = query.member()?;

    return Ok(Json(member_view_detailed(
        &target_member,
        target_profile.as_ref(),
        &target_actor,
    )));
}
