use campground_lexicon::chat::campground::bonfire::BonfireViewBasic;
use cds_schema::{models::cds::Bonfire, schema::cds};
use chrono::Utc;
use diesel::{BoolExpressionMethods, ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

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
    util::params::ensure_valid_modified_uri,
    validate_length,
    views::bonfires::bonfire_view_basic,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct UpdateBonfireBody<'a> {
    name: Option<String>,
    description: Option<String>,
    position: Option<i32>,
    avatar_uri: Option<&'a str>,
    banner_uri: Option<&'a str>,
}

#[post(
    "/xrpc/chat.campground.bonfire.updateBonfire?<query..>",
    data = "<body>"
)]
pub async fn update_bonfire<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: BonfireReferenceQuery<'a>,
    body: Json<UpdateBonfireBody<'a>>,
) -> Result<Json<BonfireViewBasic>> {
    let UpdateBonfireBody {
        name,
        description,
        position,
        avatar_uri,
        banner_uri,
    } = &body.into_inner();

    validate_length! {
        name? in 3..48
    }
    validate_length! {
        description? in ..200
    }

    let avatar_uri = &ensure_valid_modified_uri(avatar_uri)
        .map_err(|x| XRPCError::BadRequest(x.to_string()))?
        .map_passed(|x| x.to_string());
    let banner_uri = &ensure_valid_modified_uri(banner_uri)
        .map_err(|x| XRPCError::BadRequest(x.to_string()))?
        .map_passed(|x| x.to_string());

    let (campsite, member) = query.campsite_membership(&auth)?;

    let bonfire = query.bonfire()?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &campsite.id,
                query.bonfire_id,
                None
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_BONFIRES))?
    );

    let current_date = Utc::now().naive_utc();

    let mut conn = establish_connection().unwrap();

    let bonfire = diesel::update(cds::bonfire::table)
        .filter(
            cds::bonfire::campsite
                .eq(&campsite.id)
                .and(cds::bonfire::id.eq(query.bonfire_id)),
        )
        .set((
            cds::bonfire::name.eq(name.clone().unwrap_or(bonfire.name)),
            cds::bonfire::description.eq(description.clone().unwrap_or(bonfire.description)),
            cds::bonfire::priority.eq(position.clone().unwrap_or(bonfire.priority)),
            cds::bonfire::avatar.eq(avatar_uri.clone().with_fallback(bonfire.avatar)),
            cds::bonfire::banner.eq(banner_uri.clone().with_fallback(bonfire.banner)),
            cds::bonfire::updated_by.eq(&auth.actor_did),
            cds::bonfire::updated_at.eq(current_date),
        ))
        .load::<Bonfire>(&mut conn)
        .map_err(handle_select_first_error)?;

    let bonfire = bonfire.first().unwrap();

    let view = bonfire_view_basic(&bonfire);

    event_next_bonfire(event_subject, &bonfire, false, "BonfireUpdated", &view);

    return Ok(Json(view));
}
