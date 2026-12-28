use campground_lexicon::chat::campground::tent::TentViewDetailed;
use rocket::serde::json::Json;

use crate::{
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    types::{
        campsite::HasCampsiteReference,
        tent::{HasTentReference, TentReferenceQuery},
    },
    views::tents::tent_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[allow(unused_variables)]
#[get("/xrpc/chat.campground.tent.getTent?<query..>")]
pub async fn get_tent<'a>(
    auth: Authorization<'a>,
    query: TentReferenceQuery<'a>,
) -> Result<Json<TentViewDetailed>> {
    let (campsite, member) = query.campsite_membership(&auth)?;
    let tent = query.tent()?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                query.campsite_id,
                &tent.bonfire,
                Some(query.tent_key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT))?
    );

    return Ok(Json(tent_view_detailed(&tent)));
}
