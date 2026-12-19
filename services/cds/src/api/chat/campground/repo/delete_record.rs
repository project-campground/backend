#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile, TentRecord},
    schema::cds::{actor, campsite_member, profile, tent_record},
};
use diesel::{
    BoolExpressionMethods, Connection, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl,
};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::repo::get_record::GetRecordsQuery,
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
    views::records::record_view_detailed,
    xrpc::{campsite::TentInfo, error::Result},
};

#[post("/xrpc/chat.campground.repo.deleteRecord?<query..>")]
pub async fn delete_record<'a>(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    query: GetRecordsQuery<'a>,
) -> Result<Json<RecordViewDetailed>> {
    let GetRecordsQuery {
        collection,
        key,
        tent_id,
    } = query;

    let mut conn = establish_connection().unwrap();

    let record = conn.transaction(|conn| {
        let record = tent_record::table
            .filter(
                tent_record::tent
                    .eq(&auth.tent.key)
                    .and(tent_record::collection.eq(collection))
                    .and(tent_record::key.eq(key)),
            )
            .left_join(actor::table.on(tent_record::created_by.eq(actor::did)))
            .left_join(profile::table.on(tent_record::created_by.eq(profile::actor)))
            .left_join(
                campsite_member::table.on(tent_record::created_by
                    .eq(campsite_member::actor)
                    .and(tent_record::campsite.eq(campsite_member::campsite))),
            )
            .first::<(
                TentRecord,
                Option<Actor>,
                Option<Profile>,
                Option<CampsiteMember>,
            )>(conn)
            .map_err(handle_select_first_error)?;

        expect_permission!(
            PermissionCheck::member(&auth.member)
                .is_owner(&auth.campsite)
                .skip_if_owner(|permission| scoped_permission(
                    permission.fetch_roles(),
                    &auth.campsite.id,
                    &auth.tent.bonfire,
                    Some(&auth.tent.key)
                )
                .has_permissions(if record.0.created_by == auth.actor.did {
                    PermissionFlag::VIEW_TENT
                } else {
                    PermissionFlag::MANAGE_RECORDS
                }))?
        );

        diesel::delete(tent_record::table)
            .filter(
                tent_record::tent
                    .eq(&auth.tent.key)
                    .and(tent_record::collection.eq(collection))
                    .and(tent_record::key.eq(key)),
            )
            .execute(conn)
            .map_err(handle_select_first_error)?;
        Ok(record)
    })?;

    let record = record_view_detailed(
        &auth.tent,
        &record.0,
        record.1.as_ref(),
        record.2.as_ref(),
        record.3.as_ref(),
    );

    event_next_tent(event_subject, &auth.tent, false, "RecordDeleted", &record);

    return Ok(Json(record));
}
