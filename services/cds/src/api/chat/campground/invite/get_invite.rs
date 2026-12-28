use campground_lexicon::chat::campground::invite::CampsiteInviteViewGlobal;
use rocket::serde::json::Json;

use crate::{
    types::{
        campsite::HasCampsiteReference,
        invite::{HasInviteReference, InviteReferenceQuery},
    },
    views::invites::campsite_invite_view_global,
    xrpc::error::Result,
};

#[get("/xrpc/chat.campground.invite.getInvite?<query..>")]
pub async fn get_invite<'a>(
    query: InviteReferenceQuery<'a>,
) -> Result<Json<CampsiteInviteViewGlobal>> {
    let campsite = query.campsite()?;

    let (invite, actor, profile) = query.invite_and_author()?;

    return Ok(Json(campsite_invite_view_global(
        &invite,
        &campsite,
        profile.as_ref(),
        &actor,
    )));
}
