use campground_lexicon::chat::campground::bonfire::BonfireViewDetailed;
use rocket::serde::json::Json;

use crate::{
    types::{
        bonfire::{BonfireReferenceQuery, HasBonfireReference},
        campsite::HasCampsiteReference,
    },
    views::bonfires::bonfire_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.bonfire.getBonfire?<query..>")]
pub async fn get_bonfire<'a>(
    auth: Authorization<'a>,
    query: BonfireReferenceQuery<'a>,
) -> Result<Json<BonfireViewDetailed>> {
    query.campsite_membership(&auth)?;

    let bonfire = &query.bonfire()?;

    let bonfire_view = bonfire_view_detailed(bonfire);

    return Ok(Json(bonfire_view));
}
