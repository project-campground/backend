use campground_lexicon::chat::campground::bonfire::BonfireViewBasic;
use cds_schema::models::cds::Bonfire;
use chrono::Utc;
use diesel::{Connection, ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::{State, serde::json::Json};
use rsky_common::tid::Ticker;
use serde::Deserialize;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_bonfire,
    },
    realtime::data::ReactiveSubject,
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    util::params::ensure_valid_set_uri,
    validate_length,
    views::bonfires::bonfire_view_basic,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct CreateBonfireBody<'a> {
    name: String,
    description: String,
    position: i32,
    avatar_uri: Option<&'a str>,
    banner_uri: Option<&'a str>,
}

#[post(
    "/xrpc/chat.campground.bonfire.createBonfire?<query..>",
    data = "<body>"
)]
pub async fn create_bonfire<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: CampsiteReferenceQuery<'a>,
    body: Json<CreateBonfireBody<'a>>,
) -> Result<Json<BonfireViewBasic>> {
    let CreateBonfireBody {
        name,
        description,
        position,
        avatar_uri,
        banner_uri,
    } = &body.into_inner();

    validate_length! {
        name in 3..48
    }
    validate_length! {
        description in ..200
    }

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    let avatar_uri = &ensure_valid_set_uri(avatar_uri)
        .map_err(|x| XRPCError::BadRequest(x.to_string()))?
        .map(|x| x.to_string());
    let banner_uri = &ensure_valid_set_uri(banner_uri)
        .map_err(|x| XRPCError::BadRequest(x.to_string()))?
        .map(|x| x.to_string());

    let mut conn = establish_connection().unwrap();

    let bonfire = conn.transaction(|conn| {
        let existing_bonfire_count = crate::schema::cds::bonfire::table
            .filter(crate::schema::cds::bonfire::campsite.eq(&campsite.id))
            .count()
            .first::<i64>(conn)
            .map_err(handle_all_db_errors)?;

        if existing_bonfire_count >= 20 {
            return Err(XRPCError::Forbidden(
                "Cannot create more than 20 bonfires in a campsite".to_string(),
            ));
        }

        let current_date = Utc::now().naive_utc();

        let mut ticker = Ticker::new();
        let bonfire_id = ticker.next(None);

        let bonfire = diesel::insert_into(crate::schema::cds::bonfire::table)
            .values(Bonfire {
                id: bonfire_id.to_string(),
                campsite: campsite.id.clone(),
                name: name.clone(),
                description: description.clone(),
                avatar: avatar_uri.clone(),
                banner: banner_uri.clone(),
                home: false,
                priority: *position,
                created_by: auth.actor_did.clone(),
                created_at: current_date,
                updated_by: auth.actor_did,
                updated_at: current_date,
            })
            .get_result::<Bonfire>(conn)
            .map_err(handle_all_db_errors)?;

        Ok(bonfire)
    })?;

    let view = bonfire_view_basic(&bonfire);

    event_next_bonfire(event_subject, &bonfire, false, "BonfireCreated", &view);

    return Ok(Json(view));
}
