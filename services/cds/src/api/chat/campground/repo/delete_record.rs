#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::schema::cds::tent_record;
use diesel::{BoolExpressionMethods, Connection, ExpressionMethods, RunQueryDsl};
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
        campsite::HasCampsiteReference,
        record::{HasTentRecordReference, TentRecordReferenceQuery},
        tent::HasTentReference,
    },
    views::records::record_view_detailed,
    xrpc::{auth::Authorization, error::Result},
};

#[post("/xrpc/chat.campground.repo.deleteRecord?<query..>")]
pub async fn delete_record<'a>(
    auth: Authorization<'_>,
    event_subject: &State<ReactiveSubject>,
    query: TentRecordReferenceQuery<'a>,
) -> Result<Json<RecordViewDetailed>> {
    let mut conn = establish_connection().unwrap();

    let (campsite, member) = query.campsite_membership(&auth)?;
    let tent = query.tent()?;

    let record = conn.transaction(|conn| {
        let record = query.record_with_author()?;

        expect_permission!(
            PermissionCheck::member(&member)
                .is_owner(&campsite)
                .skip_if_owner(|permission| scoped_permission(
                    permission.fetch_roles(),
                    &campsite.id,
                    &tent.bonfire,
                    Some(&tent.key)
                )
                .has_permissions(if record.0.created_by == auth.actor_did {
                    PermissionFlag::VIEW_TENT
                } else {
                    PermissionFlag::MANAGE_RECORDS
                }))?
        );

        diesel::delete(tent_record::table)
            .filter(
                tent_record::tent
                    .eq(&tent.key)
                    .and(tent_record::collection.eq(&query.collection.to_string()))
                    .and(tent_record::key.eq(query.record_key)),
            )
            .execute(conn)
            .map_err(handle_select_first_error)?;
        Ok(record)
    })?;

    let record = record_view_detailed(
        &tent,
        &record.0,
        record.3.as_ref(),
        record.2.as_ref(),
        record.1.as_ref(),
    );

    event_next_tent(event_subject, &tent, false, "RecordDeleted", &record);

    return Ok(Json(record));
}
