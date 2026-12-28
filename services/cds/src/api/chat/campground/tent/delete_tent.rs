#![allow(unused_variables)]
use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::schema::cds::tent;
use diesel::{BoolExpressionMethods, Connection, ExpressionMethods, RunQueryDsl};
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
    types::{
        campsite::HasCampsiteReference,
        tent::{HasTentReference, TentReferenceQuery},
    },
    views::tents::tent_view_basic,
    xrpc::{auth::Authorization, error::Result},
};

#[post("/xrpc/chat.campground.tent.deleteTent?<query..>")]
pub async fn delete_tent<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: TentReferenceQuery<'a>,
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
    let mut conn = establish_connection().unwrap();

    conn.transaction(|conn| {
        diesel::delete(tent::table)
            .filter(
                tent::key
                    .eq(query.tent_key)
                    .and(tent::campsite.eq(query.campsite_id)),
            )
            .execute(conn)
    })
    .map_err(handle_all_db_errors)?;

    let view = tent_view_basic(&tent);
    event_next_tent(event_subject, &tent, true, "TentDeleted", &view);

    return Ok(Json(view));
}
