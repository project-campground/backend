use campground_lexicon::chat::campground::tent::TentViewBasic;
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    api::chat::campground::{
        query::TentReferenceQuery,
        tent::move_tent::{
            bonfire::move_tent_to_bonfire, parent::move_tent_to_parent, position::move_tent_to_pos,
        },
    },
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    realtime::data::ReactiveSubject,
    xrpc::{campsite::TentInfo, error::Result},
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
    auth: TentInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    query: TentReferenceQuery<'a>,
    body: Json<MoveTentBody>,
) -> Result<Json<TentViewBasic>> {
    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                &auth.tent.bonfire,
                Some(&auth.tent.key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    match body.into_inner() {
        MoveTentBody::ToBonfire {
            bonfire_id,
            position,
        } => move_tent_to_bonfire(auth, event_subject, bonfire_id, position).await,
        MoveTentBody::ToParent {
            parent_id,
            position,
        } => move_tent_to_parent(auth, event_subject, parent_id, position).await,
        MoveTentBody::ToPosition { position } => {
            move_tent_to_pos(auth, event_subject, position).await
        }
    }
}

mod bonfire;
mod parent;
mod position;
mod util;
