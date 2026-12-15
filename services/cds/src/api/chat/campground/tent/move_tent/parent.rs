use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::Tent;
use rocket::{State, serde::json::Json};
use uuid::Uuid;

use crate::{
    api::chat::campground::tent::{
        move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
        util::{check_parent_existence, ensure_can_hoist},
    },
    database::{DbConnection, establish_connection},
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

pub async fn move_tent_to_parent(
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

    if auth.tent.hoist {
        ensure_can_hoist(conn, &auth.campsite.id, &new_bonfire)?;
    }

    set_tent_pos_unchecked(conn, &auth, &new_bonfire, Some(parent_id), position)
}
