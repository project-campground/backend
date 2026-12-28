use campground_lexicon::chat::campground::campsite::CampsiteViewBasic;
use cds_schema::models::cds::Campsite;
use diesel::{ExpressionMethods, RunQueryDsl, query_dsl::methods::FilterDsl};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    helpers::{deduplicate_list, lower_list},
    validate_length,
    views::campsites::campsite_view_basic,
    xrpc::error::{Result, XRPCError},
};

#[get("/xrpc/chat.campground.campsite.getCampsites?<campsite_ids>")]
pub async fn get_campsites(campsite_ids: Vec<&str>) -> Result<Json<Vec<CampsiteViewBasic>>> {
    let mut conn = establish_connection().unwrap();

    let campsite_ids = deduplicate_list(lower_list(campsite_ids));

    validate_length! {
        campsite_ids in 1..25
    }

    let campsites = crate::schema::cds::campsite::table
        .filter(crate::schema::cds::campsite::id.eq_any(campsite_ids))
        .load::<Campsite>(&mut conn)
        .expect("Error loading campsites")
        .iter()
        .map(campsite_view_basic)
        .collect::<Vec<_>>();

    return Ok(Json(campsites));
}
