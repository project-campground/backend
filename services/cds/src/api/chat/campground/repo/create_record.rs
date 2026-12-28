#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{models::cds::TentRecord, schema::cds::tent_record};
use chrono::Utc;
use diesel::RunQueryDsl;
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
        ws::event_next_tent,
    },
    realtime::data::ReactiveSubject,
    types::{
        campsite::HasCampsiteReference, record::TentRecordReferenceQuery, tent::HasTentReference,
    },
    views::records::record_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[post("/xrpc/chat.campground.repo.createRecord?<query..>", data = "<body>")]
pub async fn create_record<'a>(
    auth: Authorization<'_>,
    event_subject: &State<ReactiveSubject>,
    query: TentRecordReferenceQuery<'a>,
    body: Json<serde_json::Value>,
) -> Result<Json<RecordViewDetailed>> {
    let value = body.into_inner();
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
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::CREATE_RECORDS))?
    );

    let mut conn = establish_connection().unwrap();

    let record = diesel::insert_into(tent_record::table)
        .values(TentRecord {
            tent: tent.key.clone(),
            campsite: campsite.id.clone(),
            key: query.record_key.to_string(),
            collection: query.collection.to_string(),
            created_by: auth.actor_did.clone(),
            created_at: Utc::now().naive_utc(),
            updated_at: None,
            value,
        })
        .returning(tent_record::all_columns)
        .get_result::<TentRecord>(&mut conn)
        .map_err(handle_select_first_error)?;

    let (actor, profile) = auth.profile()?;

    let record = record_view_detailed(
        &tent,
        &record,
        Some(&actor),
        profile.as_ref(),
        Some(&member),
    );

    event_next_tent(event_subject, &tent, false, "RecordCreated", &record);

    return Ok(Json(record));
}
