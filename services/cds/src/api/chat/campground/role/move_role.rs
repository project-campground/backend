use campground_lexicon::chat::campground::role::RoleViewBasic;
use cds_schema::{
    models::cds::Role,
    schema::cds::{self, role},
};
use chrono::Utc;
use diesel::{Connection, ExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    api::chat::campground::query::RoleReferenceQuery,
    database::{DbConnection, campsites::get_roles_from_db, establish_connection},
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    make_room_for_items,
    realtime::data::ReactiveSubject,
    views::roles::{ensure_no_higher_role, role_view_basic},
    xrpc::{
        campsite::CampsiteInfo,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct MoveRoleBody {
    position: i32,
}

#[allow(unused_variables)]
#[post("/xrpc/chat.campground.role.moveRole?<query..>", data = "<body>")]
pub async fn move_role<'a>(
    auth: CampsiteInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    query: RoleReferenceQuery<'a>,
    body: Json<MoveRoleBody>,
) -> Result<Json<RoleViewBasic>> {
    let MoveRoleBody { position } = &body.into_inner();

    let mut conn = establish_connection().unwrap();

    // Make sure the role exists
    let roles = get_roles_from_db(query.campsite)?;

    let given_role = roles.iter().find(|x| x.id == query.role);
    if given_role.is_none() {
        return Err(XRPCError::NotFound);
    }
    let given_role = given_role.unwrap();

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_ROLES))?
    );

    ensure_no_higher_role(
        auth.member.actor == auth.campsite.owner,
        &mut roles.clone(),
        given_role.priority,
        auth.member.roles.clone(),
    )?;

    let actor_max_priority = roles
        .iter()
        .filter(|x| auth.member.roles.contains(&Some(x.id)))
        .min_by(|x, y| x.priority.cmp(&y.priority))
        .map_or(i32::MAX, |role| role.priority);
    let role_pos = given_role.priority;

    if auth.campsite.owner != auth.member.actor && actor_max_priority <= *position {
        return Err(XRPCError::Forbidden(
            "The given position is lower than actor's minimum role position".to_string(),
        ));
    }

    if auth.campsite.owner != auth.member.actor && actor_max_priority <= role_pos {
        return Err(XRPCError::Forbidden(
            "The supplied role's position is lower than actor's minimum role position".to_string(),
        ));
    }

    let updated_roles = conn
        .transaction(|conn| {
            make_room_for_role(conn, query.campsite, *position)?;

            let current_date = Utc::now().naive_utc();

            diesel::update(role::table)
                .filter(role::id.eq(query.role))
                .set((
                    // Mandatory
                    role::updated_by.eq(&auth.actor.did),
                    role::updated_at.eq(current_date),
                    // Stuff changed
                    role::priority.eq(*position),
                ))
                .load::<Role>(conn)
        })
        .map_err(handle_select_first_error)?;

    let updated_role = updated_roles.first().unwrap();

    let role_view = role_view_basic(updated_role);

    event_next_campsite(event_subject, &auth.campsite.id, 0, "RoleMoved", &role_view);

    return Ok(Json(role_view));
}

fn make_room_for_role(
    conn: &mut DbConnection,
    campsite_id: &str,
    position: i32,
) -> Result<Vec<(Uuid, i32)>, diesel::result::Error> {
    use diesel::BoolExpressionMethods;
    use diesel::QueryDsl;
    use diesel::sql_types::BigInt;
    use std::ops::Add;

    make_room_for_items!(
        <Uuid> crate::schema::cds::role::table,
        crate::schema::cds::role::id,
        crate::schema::cds::role::priority,
        cds::role::campsite
            .eq(campsite_id);
        conn,
        position
    );
}
