use campground_lexicon::chat::campground::{campsite::CampsiteViewDetailed, role::RoleViewBasic};
use cds_schema::models::cds::{Campsite, Role};
use diesel::{ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    database::{campsites::get_full_campsite_member, establish_connection},
    helpers::api::handle_select_first_error,
    views::{
        campsites::campsite_view_detailed, members::member_view_basic, roles::role_view_basic,
    },
    xrpc::{campsite::CampsiteInfoBasic, error::Result},
};

#[get("/xrpc/chat.campground.campsite.getCampsite?<campsite>")]
pub async fn get_campsite(
    auth: CampsiteInfoBasic<'_>,
    campsite: &str,
) -> Result<Json<CampsiteViewDetailed>> {
    let mut conn = establish_connection().unwrap();

    // Outdated-ish data doesn't matter that much here
    let campsite_item = crate::schema::cds::campsite::table
        .filter(crate::schema::cds::campsite::id.eq(campsite))
        .first::<Campsite>(&mut conn)
        .map_err(handle_select_first_error)?;
    let roles = crate::schema::cds::role::table
        .filter(crate::schema::cds::role::campsite.eq(campsite))
        .load::<Role>(&mut conn)
        .map_err(handle_select_first_error)?
        .iter()
        .map(role_view_basic)
        .collect::<Vec<RoleViewBasic>>();

    let (member, member_profile) = get_full_campsite_member(campsite, &auth.actor.did)?;
    let campsite_view = campsite_view_detailed(
        &campsite_item,
        roles,
        member_view_basic(&member, member_profile.as_ref(), &auth.actor),
    );

    return Ok(Json(campsite_view));
}
