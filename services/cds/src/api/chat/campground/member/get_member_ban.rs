use campground_lexicon::chat::campground::member::MemberBanView;
use rocket::serde::json::Json;

use crate::{
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable},
    },
    types::{
        campsite::HasCampsiteReference,
        member::{HasMemberReference, MemberReferenceQuery},
    },
    views::members::member_ban_view,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.member.getMemberBan?<query..>")]
pub async fn get_member_ban<'a>(
    auth: Authorization<'a>,
    query: MemberReferenceQuery<'a>,
) -> Result<Json<MemberBanView>> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::BAN_MEMBERS))?
    );

    let (member_ban, profile, actor) = query.member_ban()?;

    Ok(Json(member_ban_view(&member_ban, profile.as_ref(), &actor)))
}
