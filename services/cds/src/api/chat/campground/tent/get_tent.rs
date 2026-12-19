use campground_lexicon::chat::campground::tent::TentViewDetailed;
use rocket::serde::json::Json;

use crate::{
    api::chat::campground::query::TentReferenceQuery,
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    views::tents::tent_view_detailed,
    xrpc::{campsite::TentInfo, error::Result},
};

#[allow(unused_variables)]
#[get("/xrpc/chat.campground.tent.getTent?<query..>")]
pub async fn get_tent<'a>(
    auth: TentInfo<'a>,
    query: TentReferenceQuery<'a>,
) -> Result<Json<TentViewDetailed>> {
    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                query.campsite,
                &auth.tent.bonfire,
                Some(query.tent)
            )
            .has_permissions(PermissionFlag::VIEW_TENT))?
    );

    return Ok(Json(tent_view_detailed(&auth.tent)));
}
