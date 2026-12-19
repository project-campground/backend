#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewDetailed;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile, TentRecord},
    schema::cds::{actor, campsite_member, profile, tent_record},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;
use uuid::Uuid;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
    },
    views::records::record_view_detailed,
    xrpc::{campsite::TentInfo, error::Result},
};

#[derive(FromForm)]
pub struct GetRecordsQuery<'a> {
    pub collection: &'a str,
    pub key: &'a str,
    pub tent_id: Uuid,
}

#[get("/xrpc/chat.campground.repo.getRecord?<query..>")]
pub async fn get_record<'a>(
    auth: TentInfo<'_>,
    query: GetRecordsQuery<'a>,
) -> Result<Json<RecordViewDetailed>> {
    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                &auth.tent.bonfire,
                Some(&auth.tent.key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT))?
    );

    let GetRecordsQuery {
        collection,
        key,
        tent_id,
    } = query;

    let mut conn = establish_connection().unwrap();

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
        )>(&mut conn)
        .map_err(handle_select_first_error)?;

    let record = record_view_detailed(
        &auth.tent,
        &record.0,
        record.1.as_ref(),
        record.2.as_ref(),
        record.3.as_ref(),
    );

    return Ok(Json(record));
}
