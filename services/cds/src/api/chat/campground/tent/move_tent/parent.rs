use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::{Campsite, CampsiteMember, Tent};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::tent::{
        move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
        util::{check_parent_existence, ensure_can_hoist},
    },
    database::{DbConnection, establish_connection},
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::error::{Result, XRPCError},
};

pub async fn move_tent_to_parent(
    campsite: &Campsite,
    member: &CampsiteMember,
    tent: &Tent,
    event_subject: &State<ReactiveSubject>,
    parent: String,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    let parent = if parent == "" { None } else { Some(parent) };

    // Maybe a client had failed checked
    if parent == tent.parent {
        return Ok(Json(tent_view_basic(tent)));
    } else if parent == Some(tent.key.clone()) {
        return Err(XRPCError::BadRequest(
            "Cannot set tent as its own parent or descendant".to_string(),
        ));
    }

    let mut conn = establish_connection().unwrap();

    if let Some(parent) = parent {
        move_tent_to_specified_parent(&mut conn, campsite, member, tent, &parent, position)?;
    } else {
        set_tent_pos_unchecked(&mut conn, tent, &member, &tent.bonfire, None, position)?;
    };

    handle_moved_tents(tent, event_subject)
}

fn move_tent_to_specified_parent<'a>(
    conn: &mut DbConnection,
    campsite: &Campsite,
    member: &CampsiteMember,
    tent: &Tent,
    parent: &'a str,
    position: i32,
) -> Result<(Vec<Tent>, Vec<(String, i32)>), XRPCError> {
    let new_bonfire = check_parent_existence(conn, &campsite, &member, parent)?;

    if tent.hoist {
        ensure_can_hoist(conn, &campsite.id, &new_bonfire)?;
    }

    set_tent_pos_unchecked(conn, tent, member, &tent.bonfire, Some(parent), position)
}
