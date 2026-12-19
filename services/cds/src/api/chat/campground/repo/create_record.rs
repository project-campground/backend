#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{models::cds::TentRecord, schema::cds::tent_record};
use chrono::Utc;
use diesel::RunQueryDsl;
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::repo::get_record::GetRecordsQuery,
    database::{campsites::get_full_campsite_member, establish_connection},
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
    views::records::record_view_detailed,
    xrpc::{campsite::TentInfo, error::Result},
};

#[post("/xrpc/chat.campground.repo.createRecord?<query..>", data = "<body>")]
pub async fn create_record<'a>(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    query: GetRecordsQuery<'a>,
    body: Json<serde_json::Value>,
) -> Result<Json<RecordViewDetailed>> {
    let GetRecordsQuery {
        collection,
        key,
        tent_id,
    } = query;
    let value = body.into_inner();

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                &auth.tent.bonfire,
                Some(&auth.tent.key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::CREATE_RECORDS))?
    );

    let mut conn = establish_connection().unwrap();

    let record = diesel::insert_into(tent_record::table)
        .values(TentRecord {
            tent: auth.tent.key.clone(),
            campsite: auth.campsite.id.clone(),
            key: key.to_string(),
            collection: collection.to_string(),
            created_by: auth.actor.did.clone(),
            created_at: Utc::now().naive_utc(),
            updated_at: None,
            value,
        })
        .returning(tent_record::all_columns)
        .get_result::<TentRecord>(&mut conn)
        .map_err(handle_select_first_error)?;

    let (member, profile) = get_full_campsite_member(&auth.tent.campsite, &auth.actor.did)?;

    let record = record_view_detailed(
        &auth.tent,
        &record,
        Some(&auth.actor),
        profile.as_ref(),
        Some(&member),
    );

    event_next_tent(event_subject, &auth.tent, false, "RecordCreated", &record);

    return Ok(Json(record));
}
