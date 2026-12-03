#![allow(unused_variables)]

use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::{models::cds::Tent, schema::cds};
use chrono::Utc;
use diesel::{ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    database::{establish_connection, profiles::get_profile_from_actor},
    expect_permission,
    helpers::{
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
        ws::event_next_tent,
    },
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct UpdateTentBody<'a> {
    name: Option<&'a str>,
    description: Option<&'a str>,
}

#[post("/xrpc/chat.campground.tent.updateTent?<tent_id>", data = "<body>")]
pub async fn update_tent<'a>(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    tent_id: &str,
    body: Json<UpdateTentBody<'a>>,
) -> Result<Json<TentViewBasic>> {
    let inner_body = &body.into_inner();
    if inner_body.name.is_none() && inner_body.description.is_none() {
        return Err(XRPCError::BadRequest(
            "Expected at least one property in the body".to_string(),
        ));
    } else if inner_body
        .name
        .clone()
        .map_or(false, |x| x.len() < 3 || x.len() > 48)
    {
        return Err(XRPCError::BadRequest(
            "Expected 'name' property to have a string of length 3 to 48 characters".to_string(),
        ));
    } else if inner_body
        .description
        .clone()
        .map_or(false, |x| x.len() > 200)
    {
        return Err(XRPCError::BadRequest(
            "Expected 'description' property to have a string of up to 200 characters".to_string(),
        ));
    }

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                &auth.tent.bonfire,
                Some(&auth.tent.id)
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    let (actor, profile) =
        get_profile_from_actor(auth.auth.client, auth.auth.did_document_storage, auth.actor)
            .await
            .map_err(|_| XRPCError::Unauthorized)?;

    let mut conn = establish_connection().unwrap();

    let current_date = Utc::now().naive_utc();

    let updated_tents = diesel::update(crate::schema::cds::tent::table)
        .filter(cds::tent::id.eq(auth.tent.id.clone()))
        .set((
            // All the new settings
            cds::tent::name.eq(inner_body.name.clone().unwrap_or(&auth.tent.name)),
            cds::tent::description.eq(inner_body
                .description
                .clone()
                .unwrap_or(&auth.tent.description)),
            // Mandatory
            cds::tent::updated_at.eq(current_date),
            cds::tent::updated_by.eq(&actor.did),
        ))
        .load::<Tent>(&mut conn)
        .expect("Error updating tent");

    let updated_tent = updated_tents.first().unwrap();

    let view = tent_view_basic(&updated_tent);
    event_next_tent(event_subject, &updated_tent, false, "TentUpdated", &view);

    return Ok(Json(view));
}
