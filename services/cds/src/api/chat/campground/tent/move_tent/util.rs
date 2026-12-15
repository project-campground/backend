use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::{models::cds::Tent, schema::cds};
use chrono::Utc;
use diesel::{BoolExpressionMethods, Connection, ExpressionMethods, RunQueryDsl};
use diesel::{PgExpressionMethods, QueryDsl};
use rocket::{State, serde::json::Json};
use uuid::Uuid;

use crate::{
    database::DbConnection,
    helpers::{api::handle_all_db_errors, ws::event_next_tent},
    make_room_for_items,
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

pub fn handle_moved_tents(
    auth: &TentInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    result: (Vec<Tent>, Vec<(Uuid, i32)>),
) -> Result<Json<TentViewBasic>, XRPCError> {
    let tent = result.0.first().unwrap();

    let view = tent_view_basic(tent);
    event_next_tent(event_subject, &auth.tent, false, "TentMoved", &view);

    Ok(Json(view))
}

pub fn set_tent_pos_unchecked(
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

pub fn make_room_for_tent(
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
