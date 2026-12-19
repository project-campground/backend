use campground_lexicon::chat::campground::bonfire::BonfireViewBasic;
use cds_schema::schema::cds;
use diesel::{BoolExpressionMethods, ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::query::BonfireReferenceQuery,
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
        ws::event_next_bonfire,
    },
    realtime::data::ReactiveSubject,
    views::bonfires::bonfire_view_basic,
    xrpc::{campsite::BonfireInfo, error::Result},
};

#[post("/xrpc/chat.campground.bonfire.deleteBonfire?<query..>")]
pub async fn delete_bonfire<'a>(
    auth: BonfireInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    query: BonfireReferenceQuery<'a>,
) -> Result<Json<BonfireViewBasic>> {
    let mut conn = establish_connection().unwrap();

    if auth.bonfire.home {
        return Err(crate::xrpc::error::XRPCError::BadRequest(
            "Can't delete home bonfire".to_string(),
        ));
    }

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                query.campsite,
                query.bonfire,
                None
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_BONFIRES))?
    );

    diesel::delete(cds::bonfire::table)
        .filter(
            cds::bonfire::campsite
                .eq(&auth.bonfire.campsite)
                .and(cds::bonfire::id.eq(query.bonfire)),
        )
        .execute(&mut conn)
        .map_err(handle_select_first_error)?;

    let view = bonfire_view_basic(&auth.bonfire);
    event_next_bonfire(event_subject, &auth.bonfire, true, "BonfireDeleted", &view);

    return Ok(Json(view));
}
