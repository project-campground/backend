use campground_lexicon::chat::campground::{campsite::CampsiteViewDetailed, role::RoleViewBasic};
use rocket::serde::json::Json;

use crate::{
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    views::{
        campsites::campsite_view_detailed, members::member_view_basic, roles::role_view_basic,
    },
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.campsite.getCampsite?<query..>")]
pub async fn get_campsite<'a>(
    auth: Authorization<'a>,
    query: CampsiteReferenceQuery<'a>,
) -> Result<Json<CampsiteViewDetailed>> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    // Outdated-ish data doesn't matter that much here
    let roles = query
        .roles()?
        .iter()
        .map(role_view_basic)
        .collect::<Vec<RoleViewBasic>>();

    let (actor, profile) = auth.profile()?;
    let campsite_view = campsite_view_detailed(
        &campsite,
        roles,
        member_view_basic(&member, profile.as_ref(), &actor),
    );

    return Ok(Json(campsite_view));
}
