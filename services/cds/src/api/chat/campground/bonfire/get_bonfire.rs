use campground_lexicon::chat::campground::bonfire::BonfireViewDetailed;
use cds_schema::models::cds::Bonfire;
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    api::chat::campground::query::BonfireReferenceQuery,
    database::establish_connection,
    views::bonfires::bonfire_view_detailed,
    xrpc::{campsite::CampsiteInfoBasic, error::Result},
};

#[get("/xrpc/chat.campground.bonfire.getBonfire?<query..>")]
pub async fn get_bonfire<'a>(
    _auth: CampsiteInfoBasic<'a>,
    query: BonfireReferenceQuery<'a>,
) -> Result<Json<BonfireViewDetailed>> {
    let mut conn = establish_connection().unwrap();

    let bonfire = &crate::schema::cds::bonfire::table
        .filter(
            crate::schema::cds::bonfire::campsite
                .eq(query.campsite)
                .and(crate::schema::cds::bonfire::id.eq(query.bonfire)),
        )
        .first::<Bonfire>(&mut conn)
        .expect("Error loading campsite's bonfire");

    let bonfire_view = bonfire_view_detailed(bonfire);

    return Ok(Json(bonfire_view));
}
