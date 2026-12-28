use campground_lexicon::chat::campground::tent::TentViewBasic;
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    api::chat::campground::tent::move_tent::{
        bonfire::move_tent_to_bonfire, parent::move_tent_to_parent, position::move_tent_to_pos,
    },
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    realtime::data::ReactiveSubject,
    types::{
        campsite::HasCampsiteReference,
        tent::{HasTentReference, TentReferenceQuery},
    },
    xrpc::{auth::Authorization, error::Result},
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
#[serde(untagged)]
pub enum MoveTentBody {
    #[serde(rename_all = "camelCase")]
    ToBonfire {
        bonfire_id: String,
        position: i32,
    },
    #[serde(rename_all = "camelCase")]
    ToParent {
        parent_id: String,
        position: i32,
    },
    ToPosition {
        position: i32,
    },
}

#[allow(unused_variables)]
#[post("/xrpc/chat.campground.tent.moveTent?<query..>", data = "<body>")]
pub async fn move_tent<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: TentReferenceQuery<'a>,
    body: Json<MoveTentBody>,
) -> Result<Json<TentViewBasic>> {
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
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    match body.into_inner() {
        MoveTentBody::ToBonfire {
            bonfire_id,
            position,
        } => {
            move_tent_to_bonfire(
                &campsite,
                &member,
                &tent,
                event_subject,
                bonfire_id,
                position,
            )
            .await
        }
        MoveTentBody::ToParent {
            parent_id,
            position,
        } => {
            move_tent_to_parent(
                &campsite,
                &member,
                &tent,
                event_subject,
                parent_id,
                position,
            )
            .await
        }
        MoveTentBody::ToPosition { position } => {
            move_tent_to_pos(&member, &tent, event_subject, position).await
        }
    }
}

mod bonfire;
mod parent;
mod position;
mod util;
