use campground_lexicon::chat::campground::role::{GetRolesOutput, RoleViewBasic};
use rocket::serde::json::Json;

use crate::{
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    views::roles::role_view_basic,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.role.getRoles?<query..>")]
pub async fn get_roles<'a>(
    auth: Authorization<'a>,
    query: CampsiteReferenceQuery<'a>,
) -> Result<Json<GetRolesOutput>> {
    query.campsite_membership(&auth)?;

    let roles = query
        .roles()?
        .iter()
        .map(role_view_basic)
        .collect::<Vec<RoleViewBasic>>();

    return Ok(Json(GetRolesOutput { roles }));
}
