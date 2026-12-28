#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{
    models::cds::{Actor, Campsite, Profile, Tent, TentRecord},
    schema::cds::{actor, profile, tent_record},
};
use chrono::Utc;
use diesel::{
    BoolExpressionMethods, Connection, ExpressionMethods, JoinOnDsl, OptionalExtension, QueryDsl,
    RunQueryDsl,
};
use rocket::{State, serde::json::Json};
use serde_json::Value;

use crate::{
    database::{DbConnection, establish_connection, profiles::get_profile_and_actor_from_db},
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
    types::{campsite::HasCampsiteReference, tent::HasTentReference},
    views::records::record_view_detailed,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(FromForm)]
pub struct PutRecordsQuery<'a> {
    pub collection: &'a str,
    pub key: &'a str,
    pub tent: &'a str,
    pub campsite: &'a str,
}
impl<'a> HasCampsiteReference<'a> for PutRecordsQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite
    }
}
impl<'a> HasTentReference<'a> for PutRecordsQuery<'a> {
    fn tent_key(&self) -> &'a str {
        self.tent
    }
}

#[post("/xrpc/chat.campground.repo.putRecord?<query..>", data = "<body>")]
pub async fn put_record<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: PutRecordsQuery<'a>,
    body: Json<serde_json::Value>,
) -> Result<Json<RecordViewDetailed>> {
    let PutRecordsQuery {
        collection,
        key,
        tent,
        campsite,
    } = query;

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

    let record = conn.transaction(|conn| {
        let record = tent_record::table
            .filter(
                tent_record::tent
                    .eq(&tent.key)
                    .and(tent_record::collection.eq(collection))
                    .and(tent_record::key.eq(key)),
            )
            .left_join(profile::table.on(tent_record::created_by.eq(profile::actor)))
            .left_join(actor::table.on(tent_record::created_by.eq(actor::did)))
            .first::<(TentRecord, Option<Profile>, Option<Actor>)>(conn)
            .optional()
            .map_err(handle_select_first_error)?;

        if let Some(record) = record {
            update_record(conn, &auth.actor_did, &tent, event_subject, record, value)
        } else {
            create_record(
                conn,
                &auth.actor_did,
                &campsite,
                &tent,
                event_subject,
                key,
                collection,
                value,
            )
        }
    })?;

    let (actor, profile) = auth.profile()?;

    let record = record_view_detailed(
        &tent,
        &record.0,
        Some(&actor),
        record.1.as_ref(),
        Some(&member),
    );

    event_next_tent(event_subject, &tent, false, "RecordUpdated", &record);

    return Ok(Json(record));
}

fn update_record<'a>(
    conn: &mut DbConnection,
    actor_did: &str,
    tent: &Tent,
    event_subject: &State<ReactiveSubject>,
    record: (TentRecord, Option<Profile>, Option<Actor>),
    value: Value,
) -> Result<(TentRecord, Option<Profile>, Option<Actor>)> {
    if record.0.created_by != actor_did {
        return Err(XRPCError::Forbidden(
            "Cannot modify record that is not yours".to_string(),
        ));
    }

    diesel::update(tent_record::table)
        .filter(
            tent_record::tent
                .eq(&tent.key)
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
    actor_did: &str,
    campsite: &Campsite,
    tent: &Tent,
    event_subject: &State<ReactiveSubject>,
    key: &'a str,
    collection: &'a str,
    value: Value,
) -> Result<(TentRecord, Option<Profile>, Option<Actor>)> {
    let records = diesel::insert_into(tent_record::table)
        .values(TentRecord {
            key: key.to_string(),
            collection: collection.to_string(),
            tent: tent.key.clone(),
            campsite: campsite.id.clone(),
            created_by: actor_did.to_string(),
            created_at: Utc::now().naive_utc(),
            updated_at: None,
            value,
        })
        .returning(tent_record::all_columns)
        .load::<TentRecord>(conn)
        .map_err(handle_select_first_error)?;

    let record = records.first().unwrap();

    let (actor, profile) = get_profile_and_actor_from_db(actor_did)?;

    Ok((record.clone(), profile, Some(actor)))
}
