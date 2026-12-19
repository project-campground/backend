use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::Tent;
use rocket::{State, serde::json::Json};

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
    parent: String,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    let parent = if parent == "" { None } else { Some(parent) };

    // Maybe a client had failed checked
    if parent == auth.tent.parent {
        return Ok(Json(tent_view_basic(&auth.tent)));
    } else if parent == Some(auth.tent.key.clone()) {
        return Err(XRPCError::BadRequest(
            "Cannot set tent as its own parent or descendant".to_string(),
        ));
    }

    let mut conn = establish_connection().unwrap();

    let result = (if let Some(parent) = parent {
        move_tent_to_specified_parent(&mut conn, &auth, &parent, position)
    } else {
        set_tent_pos_unchecked(&mut conn, &auth, &auth.tent.bonfire, None, position)
    })?;

    handle_moved_tents(&auth, event_subject, result)
}

fn move_tent_to_specified_parent<'a>(
    conn: &mut DbConnection,
    auth: &TentInfo<'_>,
    parent: &'a str,
    position: i32,
) -> Result<(Vec<Tent>, Vec<(String, i32)>), XRPCError> {
    let new_bonfire = check_parent_existence(conn, &auth.campsite, &auth.member, parent)?;

    if auth.tent.hoist {
        ensure_can_hoist(conn, &auth.campsite.id, &new_bonfire)?;
    }

    set_tent_pos_unchecked(conn, &auth, &new_bonfire, Some(parent), position)
}
