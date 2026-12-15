use campground_lexicon::chat::campground::tent::TentViewBasic;
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::tent::{
        move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
        util::{check_bonfire_existence, ensure_can_hoist},
    },
    database::establish_connection,
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::{campsite::TentInfo, error::XRPCError},
};

pub async fn move_tent_to_bonfire(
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

    if auth.tent.hoist {
        ensure_can_hoist(&mut conn, &auth.campsite.id, &bonfire_id)?;
    }

    handle_moved_tents(
        &auth,
        event_subject,
        set_tent_pos_unchecked(&mut conn, &auth, &bonfire_id, None, position)?,
    )
}
