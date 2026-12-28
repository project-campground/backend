use campground_lexicon::chat::campground::campsite::CampsiteViewBasic;
use cds_schema::{models::cds::Campsite, schema::cds};
use chrono::Utc;
use diesel::{ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite_global,
    },
    realtime::data::ReactiveSubject,
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    util::params::{AsParamValue, ensure_valid_modified_uri},
    validate_length,
    views::campsites::campsite_view_basic,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct UpdateCampsiteBody<'a> {
    name: Option<&'a str>,
    description: Option<&'a str>,
    vanity_url: Option<&'a str>,
    tags: Option<Vec<&'a str>>,
    avatar_uri: Option<&'a str>,
    banner_uri: Option<&'a str>,
}

#[post(
    "/xrpc/chat.campground.campsite.updateCampsite?<query..>",
    data = "<body>"
)]
pub async fn update_campsite<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: CampsiteReferenceQuery<'a>,
    body: Json<UpdateCampsiteBody<'a>>,
) -> Result<Json<CampsiteViewBasic>> {
    let UpdateCampsiteBody {
        name,
        description,
        vanity_url,
        tags,
        avatar_uri,
        banner_uri,
    } = &body.into_inner();

    validate_length! {
        name? in 3..48
    }
    validate_length! {
        description? in 3..48
    }
    validate_length! {
        vanity_url? in ..48
    }
    let vanity_url = &vanity_url.as_value();

    validate_length! {
        tags? in ..10
    }
    validate_length! {
        tags?[] in ..20
    }
    let tags = &tags.clone().map(|x| {
        x.iter()
            .map(|x| Some(x.to_string()))
            .collect::<Vec<Option<String>>>()
    });
    let avatar_uri =
        &ensure_valid_modified_uri(avatar_uri).map_err(|x| XRPCError::BadRequest(x.to_string()))?;
    let banner_uri =
        &ensure_valid_modified_uri(banner_uri).map_err(|x| XRPCError::BadRequest(x.to_string()))?;

    let (campsite, member) = query.campsite_membership(&auth)?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_CAMPSITE))?
    );

    let mut conn = establish_connection().unwrap();

    let current_date = Utc::now().naive_utc();

    let campsite = diesel::update(cds::campsite::table)
        .filter(cds::campsite::id.eq(&campsite.id))
        .set((
            cds::campsite::name.eq(name.unwrap_or(campsite.name.as_str())),
            cds::campsite::description.eq(description.unwrap_or(campsite.description.as_str())),
            cds::campsite::tags.eq(tags.clone().unwrap_or(campsite.tags)),
            cds::campsite::vanity_url.eq(vanity_url
                .clone()
                .with_fallback(campsite.vanity_url.as_deref())),
            cds::campsite::avatar.eq(avatar_uri
                .clone()
                .with_fallback(campsite.avatar.as_ref().map(|x| x.as_str()))),
            cds::campsite::banner.eq(banner_uri
                .clone()
                .with_fallback(campsite.banner.as_ref().map(|x| x.as_str()))),
            cds::campsite::updated_by.eq(&auth.actor_did),
            cds::campsite::updated_at.eq(current_date),
        ))
        .get_result::<Campsite>(&mut conn)
        .map_err(handle_select_first_error)?;

    let campsite_view = campsite_view_basic(&campsite);

    event_next_campsite_global(
        event_subject,
        &campsite.id,
        "CampsiteUpdated",
        &campsite_view,
    );

    return Ok(Json(campsite_view));
}
