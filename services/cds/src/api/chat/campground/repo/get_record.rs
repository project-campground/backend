use campground_lexicon::chat::campground::records::RecordViewDetailed;
use rocket::serde::json::Json;

use crate::{
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    types::{
        campsite::HasCampsiteReference,
        record::{HasTentRecordReference, TentRecordReferenceQuery},
        tent::HasTentReference,
    },
    views::records::record_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.repo.getRecord?<query..>")]
pub async fn get_record<'a>(
    auth: Authorization<'_>,
    query: TentRecordReferenceQuery<'a>,
) -> Result<Json<RecordViewDetailed>> {
    let (campsite, member) = query.campsite_membership(&auth)?;
    let tent = query.tent()?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &campsite.id,
                &tent.bonfire,
                Some(&tent.key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT))?
    );

    let (record, author_member, author_profile, author_actor) = query.record_with_author()?;

    let record = record_view_detailed(
        &tent,
        &record,
        author_actor.as_ref(),
        author_profile.as_ref(),
        author_member.as_ref(),
    );

    return Ok(Json(record));
}
