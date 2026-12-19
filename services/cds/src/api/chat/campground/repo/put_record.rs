#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{
    models::cds::{Profile, TentRecord},
    schema::cds::{profile, tent_record},
};
use chrono::Utc;
use diesel::{
    BoolExpressionMethods, Connection, ExpressionMethods, JoinOnDsl, OptionalExtension, QueryDsl,
    RunQueryDsl,
};
use rocket::{State, serde::json::Json};
use serde_json::Value;
use uuid::Uuid;

use crate::{
    database::{DbConnection, campsites::get_full_campsite_member, establish_connection},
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
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

#[derive(FromForm)]
pub struct PutRecordsQuery<'a> {
    pub collection: &'a str,
    pub key: &'a str,
    pub tent_id: Uuid,
}

#[post("/xrpc/chat.campground.repo.putRecord?<query..>", data = "<body>")]
pub async fn put_record<'a>(
    auth: TentInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    query: PutRecordsQuery<'a>,
    body: Json<serde_json::Value>,
) -> Result<Json<RecordViewDetailed>> {
    let PutRecordsQuery {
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

    let record = conn.transaction(|conn| {
        let record = tent_record::table
            .filter(
                tent_record::tent
                    .eq(&auth.tent.key)
                    .and(tent_record::collection.eq(collection))
                    .and(tent_record::key.eq(key)),
            )
            .left_join(profile::table.on(tent_record::created_by.eq(profile::actor)))
            .first::<(TentRecord, Option<Profile>)>(conn)
            .optional()
            .map_err(handle_select_first_error)?;

        if let Some(record) = record {
            update_record(conn, &auth, event_subject, record, value)
        } else {
            create_record(conn, &auth, event_subject, key, collection, value)
        }
    })?;

    let (member, profile) = get_full_campsite_member(&auth.tent.campsite, &auth.actor.did)?;

    let record = record_view_detailed(
        &auth.tent,
        &record.0,
        Some(&auth.actor),
        record.1.as_ref(),
        Some(&auth.member),
    );

    event_next_tent(event_subject, &auth.tent, false, "RecordUpdated", &record);

    return Ok(Json(record));
}

fn update_record<'a>(
    conn: &mut DbConnection,
    auth: &TentInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    record: (TentRecord, Option<Profile>),
    value: Value,
) -> Result<(TentRecord, Option<Profile>)> {
    if record.0.created_by != auth.actor.did {
        return Err(XRPCError::Forbidden(
            "Cannot modify record that is not yours".to_string(),
        ));
    }

    diesel::update(tent_record::table)
        .filter(
            tent_record::tent
                .eq(&auth.tent.key)
                .and(tent_record::collection.eq(&record.0.collection))
                .and(tent_record::key.eq(&record.0.key)),
        )
        .set((
            tent_record::updated_at.eq(Utc::now().naive_utc()),
            tent_record::value.eq(value),
        ))
        .execute(conn)
        .map_err(handle_select_first_error)?;

    Ok(record)
}
fn create_record<'a>(
    conn: &mut DbConnection,
    auth: &TentInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    key: &'a str,
    collection: &'a str,
    value: Value,
) -> Result<(TentRecord, Option<Profile>)> {
    let records = diesel::insert_into(tent_record::table)
        .values(TentRecord {
            key: key.to_string(),
            collection: collection.to_string(),
            tent: auth.tent.key.clone(),
            campsite: auth.campsite.id.clone(),
            created_by: auth.actor.did.clone(),
            created_at: Utc::now().naive_utc(),
            updated_at: None,
            value,
        })
        .returning(tent_record::all_columns)
        .load::<TentRecord>(conn)
        .map_err(handle_select_first_error)?;

    let record = records.first().unwrap();

    Ok((record.clone(), None))
}
