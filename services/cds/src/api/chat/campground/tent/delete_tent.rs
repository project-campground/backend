#![allow(unused_variables)]
use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::schema::cds::tent;
use diesel::{Connection, ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
        ws::event_next_tent,
    },
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{campsite::TentInfo, error::Result},
};

#[post("/xrpc/chat.campground.tent.deleteTent?<tent_id>")]
pub async fn delete_tent(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    tent_id: &str,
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
    let mut conn = establish_connection().unwrap();

    conn.transaction(|conn| {
        diesel::delete(tent::table)
            .filter(tent::key.eq(&auth.tent.key))
            .execute(conn)
    })
    .map_err(handle_all_db_errors)?;

    let view = tent_view_basic(&auth.tent);
    event_next_tent(event_subject, &auth.tent, true, "TentDeleted", &view);

    return Ok(Json(view));
}
