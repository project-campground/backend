use campground_lexicon::chat::campground::bonfire::BonfireViewBasic;
use cds_schema::schema::cds;
use diesel::{BoolExpressionMethods, ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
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
    types::{
        bonfire::{BonfireReferenceQuery, HasBonfireReference},
        campsite::HasCampsiteReference,
    },
    views::bonfires::bonfire_view_basic,
    xrpc::{auth::Authorization, error::Result},
};

#[post("/xrpc/chat.campground.bonfire.deleteBonfire?<query..>")]
pub async fn delete_bonfire<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: BonfireReferenceQuery<'a>,
) -> Result<Json<BonfireViewBasic>> {
    let mut conn = establish_connection().unwrap();

    let (campsite, member) = query.campsite_membership(&auth)?;
    let bonfire = query.bonfire()?;

    if bonfire.home {
        return Err(crate::xrpc::error::XRPCError::BadRequest(
            "Can't delete home bonfire".to_string(),
        ));
    }

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                query.campsite_id,
                &bonfire.id,
                None
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_BONFIRES))?
    );

    diesel::delete(cds::bonfire::table)
        .filter(
            cds::bonfire::campsite
                .eq(&bonfire.campsite)
                .and(cds::bonfire::id.eq(&bonfire.id)),
        )
        .execute(&mut conn)
        .map_err(handle_select_first_error)?;

    let view = bonfire_view_basic(&bonfire);
    event_next_bonfire(event_subject, &bonfire, true, "BonfireDeleted", &view);

    return Ok(Json(view));
}
