use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::{models::cds::Tent, schema::cds};
use chrono::Utc;
use diesel::{BoolExpressionMethods, Connection, ExpressionMethods, RunQueryDsl};
use diesel::{PgExpressionMethods, QueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::helpers::permissions::check::{
    PermissionCheck, PermissionCheckTestable, scoped_permission,
};
use crate::{
    api::chat::campground::tent::util::{check_bonfire_existence, check_parent_existence},
    database::{DbConnection, establish_connection},
    expect_permission,
    helpers::{api::handle_all_db_errors, permissions::PermissionFlag, ws::event_next_tent},
    make_room_for_items,
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
#[serde(untagged)]
pub enum MoveTentBody {
    #[serde(rename_all = "camelCase")]
    ToBonfire {
        bonfire_id: String,
        position: i32,
    },
    #[serde(rename_all = "camelCase")]
    ToParent {
        parent_id: String,
        position: i32,
    },
    ToPosition {
        position: i32,
    },
}

#[allow(unused_variables)]
#[post("/xrpc/chat.campground.tent.moveTent?<tent_id>", data = "<body>")]
pub async fn move_tent(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    tent_id: &str,
    body: Json<MoveTentBody>,
) -> Result<Json<TentViewBasic>> {
    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                &auth.tent.bonfire,
                Some(&auth.tent.id)
            )
            .has_permissions(PermissionFlag::VIEW_CONTENT | PermissionFlag::MANAGE_TENTS))?
    );

    match body.into_inner() {
        MoveTentBody::ToBonfire {
            bonfire_id,
            position,
        } => move_tent_to_bonfire(auth, event_subject, bonfire_id, position).await,
        MoveTentBody::ToParent {
            parent_id,
            position,
        } => move_tent_to_parent(auth, event_subject, parent_id, position).await,
        MoveTentBody::ToPosition { position } => {
            move_tent_to_pos(auth, event_subject, position).await
        }
    }
}

fn handle_moved_tents(
    auth: &TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    result: (Vec<Tent>, Vec<(Uuid, i32)>),
) -> Result<Json<TentViewBasic>, XRPCError> {
    let tent = result.0.first().unwrap();

    let view = tent_view_basic(tent);
    event_next_tent(event_subject, &auth.tent, false, "TentMoved", &view);

    Ok(Json(view))
}

async fn move_tent_to_pos(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    let mut conn = establish_connection().unwrap();

    handle_moved_tents(
        &auth,
        event_subject,
        set_tent_pos_unchecked(
            &mut conn,
            &auth,
            &auth.tent.bonfire,
            auth.tent.parent,
            position,
        )?,
    )
}

async fn move_tent_to_bonfire(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    bonfire_id: String,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    // Maybe a client had failed checked
    if bonfire_id == auth.tent.bonfire {
        return Ok(Json(tent_view_basic(&auth.tent)));
    }

    let mut conn = establish_connection().unwrap();

    check_bonfire_existence(&mut conn, &auth.campsite, &auth.member, &bonfire_id)?;

    handle_moved_tents(
        &auth,
        event_subject,
        set_tent_pos_unchecked(&mut conn, &auth, &bonfire_id, None, position)?,
    )
}

async fn move_tent_to_parent(
    auth: TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    parent_id: String,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    let parent_id = if parent_id == "" {
        None
    } else {
        Some(uuid::Uuid::parse_str(&parent_id).map_err(|_| {
            XRPCError::BadRequest("Invalid UUID format for category_id".to_string())
        })?)
    };

    // Maybe a client had failed checked
    if parent_id == auth.tent.parent {
        return Ok(Json(tent_view_basic(&auth.tent)));
    } else if parent_id == Some(auth.tent.id) {
        return Err(XRPCError::BadRequest(
            "Cannot set tent as its own parent or descendant".to_string(),
        ));
    }

    let mut conn = establish_connection().unwrap();

    let result = (if let Some(parent_id) = parent_id {
        move_tent_to_specified_parent(&mut conn, &auth, parent_id, position)
    } else {
        set_tent_pos_unchecked(&mut conn, &auth, &auth.tent.bonfire, None, position)
    })?;

    handle_moved_tents(&auth, event_subject, result)
}

fn move_tent_to_specified_parent(
    conn: &mut DbConnection,
    auth: &TentInfo<'_>,
    parent_id: Uuid,
    position: i32,
) -> Result<(Vec<Tent>, Vec<(Uuid, i32)>), XRPCError> {
    let new_bonfire = check_parent_existence(conn, &auth.campsite, &auth.member, parent_id)?;

    set_tent_pos_unchecked(conn, &auth, &new_bonfire, Some(parent_id), position)
}

fn set_tent_pos_unchecked(
    conn: &mut DbConnection,
    auth: &TentInfo<'_>,
    bonfire_id: &str,
    parent_id: Option<Uuid>,
    position: i32,
) -> Result<(Vec<Tent>, Vec<(Uuid, i32)>), XRPCError> {
    conn.transaction(|conn| {
        let also_moved = make_room_for_tent(conn, &auth.tent.bonfire, parent_id, position)?;

        let current_date = Utc::now().naive_utc();

        Ok((
            diesel::update(crate::schema::cds::tent::table)
                .filter(cds::tent::id.eq(auth.tent.id))
                .set((
                    // All the new settings
                    cds::tent::priority.eq(position),
                    cds::tent::parent.eq(parent_id),
                    cds::tent::bonfire.eq(bonfire_id),
                    // Mandatory
                    cds::tent::updated_at.eq(current_date),
                    cds::tent::updated_by.eq(&auth.actor.did),
                ))
                .load::<Tent>(conn)?,
            also_moved,
        ))
    })
    .map_err(handle_all_db_errors)
}

fn make_room_for_tent(
    conn: &mut DbConnection,
    bonfire_id: &str,
    parent_id: Option<Uuid>,
    position: i32,
) -> Result<Vec<(Uuid, i32)>, diesel::result::Error> {
    use diesel::sql_types::BigInt;
    use std::ops::Add;

    make_room_for_items!(
        crate::schema::cds::tent::table,
        crate::schema::cds::tent::id,
        crate::schema::cds::tent::priority,
        cds::tent::bonfire
            .eq(bonfire_id)
            // Only see if there are tents in the same position AND category
            // It doesn't affect how it appears if it's in different category
            .and(
                cds::tent::parent
                    .is_not_distinct_from(parent_id),
            );
        conn,
        position
    );
}
