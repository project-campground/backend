use campground_lexicon::chat::campground::permission::PermissionViewEmbedded;
use cds_schema::{
    models::cds::{Campsite, CampsiteMember, Permission},
    schema::cds::permission,
};
use chrono::Utc;
use diesel::{
    BoolExpressionMethods, Connection, ExpressionMethods, PgExpressionMethods, RunQueryDsl,
    upsert::on_constraint,
};
use rocket::{State, serde::json::Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    database::DbConnection,
    helpers::{
        api::handle_all_db_errors, permissions::state::INVALID_PERMISSION_FLAG_MASK, ws::event_next,
    },
    realtime::data::{ReactiveSubject, ReactiveSubjectData},
    views::permissions::permission_view_embedded,
    xrpc::error::XRPCError,
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct UpdatePermissionBody {
    pub permissions: u64,
}

/// Makes sure that there isn't 0b01 flag anywhere within 2-bit bit-mask, which is invalid value.
/// The only valid values are 0b10 (deny), 0b11 (allow), 0b00 (pass)
/// Hoping this bullshit works as intended and I am not dumb
pub fn has_invalid_flag(permission: &u64) -> bool {
    let only_last_flag_digit = permission & INVALID_PERMISSION_FLAG_MASK;
    let first_digit_as_inverted_last = !(permission >> 1);

    (only_last_flag_digit & first_digit_as_inverted_last) != 0u64
}

pub fn update_permission_in_database<'a>(
    conn: &mut DbConnection,
    event_subject: &State<ReactiveSubject>,
    campsite: Campsite,
    member: CampsiteMember,
    bonfire_id: &'a str,
    tent_key: Option<&'a str>,
    target_actor: Option<&'a str>,
    target_role: Option<Uuid>,
    permissions: u64,
) -> Result<Json<PermissionViewEmbedded>, XRPCError> {
    let campsite_id = campsite.id.clone();

    let modified_permissions = conn
        .transaction(move |conn| {
            if permissions == 0 {
                delete_permission(
                    conn,
                    &campsite_id,
                    bonfire_id,
                    tent_key.clone(),
                    target_role.clone(),
                    target_actor.clone(),
                )
            } else {
                create_or_update_permission(
                    conn,
                    &member.actor,
                    &campsite_id,
                    bonfire_id,
                    tent_key,
                    target_role.clone(),
                    target_actor.clone(),
                    permissions,
                )
            }
        })
        .map_err(handle_all_db_errors)?;

    let permission = modified_permissions.first().map_or_else(
        || PermissionViewEmbedded {
            permissions: permissions.to_string(),
            user_id: target_actor.map(str::to_owned),
            role_id: target_role.clone(),
        },
        |permission| permission_view_embedded(permission),
    );

    event_next(event_subject, "PermissionUpdated", &permission, |binary| {
        ReactiveSubjectData::CampsitePermissionUpdated {
            campsite_id: campsite.id.clone(),
            bonfire_id: bonfire_id.to_string(),
            tent_id: tent_key.map(str::to_owned),
            user_id: target_actor.map(str::to_owned),
            role_id: target_role.clone(),
            binary,
        }
    });

    Ok(Json(permission))
}

pub fn delete_permission<'a>(
    conn: &mut DbConnection,
    campsite_id: &'a str,
    bonfire_id: &'a str,
    tent_id: Option<&'a str>,
    role_id: Option<Uuid>,
    actor: Option<&'a str>,
) -> Result<Vec<Permission>, diesel::result::Error> {
    diesel::delete(permission::table)
        .filter(
            permission::campsite.eq(campsite_id).and(
                permission::bonfire
                    .eq(bonfire_id)
                    .and(permission::tent.is_not_distinct_from(tent_id))
                    .and(permission::role.is_not_distinct_from(role_id))
                    .and(permission::actor.is_not_distinct_from(actor)),
            ),
        )
        .returning(permission::all_columns)
        .load::<Permission>(conn)
}

pub fn create_or_update_permission<'a>(
    conn: &mut DbConnection,
    created_by: &'a str,
    campsite_id: &'a str,
    bonfire_id: &'a str,
    tent_id: Option<&'a str>,
    role_id: Option<Uuid>,
    actor: Option<&'a str>,
    permissions: u64,
) -> Result<Vec<Permission>, diesel::result::Error> {
    let current_date = Utc::now().naive_utc();

    diesel::insert_into(permission::table)
        .values(Permission {
            id: uuid::Uuid::new_v4(),
            campsite: campsite_id.to_string(),
            role: role_id,
            actor: actor.map(str::to_string),
            tent: tent_id.map(str::to_string),
            bonfire: bonfire_id.to_string(),
            permissions: permissions as i64,
            created_by: created_by.to_string(),
            created_at: current_date,
            updated_by: created_by.to_string(),
            updated_at: current_date,
        })
        .on_conflict(on_constraint("permission_unique_keys"))
        .do_update()
        .set((
            permission::permissions.eq(permissions as i64),
            permission::updated_by.eq(created_by),
            permission::updated_at.eq(current_date),
        ))
        .returning(permission::all_columns)
        .load::<Permission>(conn)
}

pub mod role;
pub mod user;
