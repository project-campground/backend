use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::{Campsite, CampsiteMember, Tent};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::tent::{
        move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
        util::{check_bonfire_existence, ensure_can_hoist},
    },
    database::establish_connection,
    realtime::data::ReactiveSubject,
    views::tents::tent_view_basic,
    xrpc::error::XRPCError,
};

pub async fn move_tent_to_bonfire(
    campsite: &Campsite,
    member: &CampsiteMember,
    tent: &Tent,
    event_subject: &State<ReactiveSubject>,
    bonfire_id: String,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    // Maybe a client had failed checked
    if bonfire_id == tent.bonfire {
        return Ok(Json(tent_view_basic(tent)));
    }

    let mut conn = establish_connection().unwrap();

    check_bonfire_existence(&mut conn, campsite, member, &bonfire_id)?;

    if tent.hoist {
        ensure_can_hoist(&mut conn, &campsite.id, &bonfire_id)?;
    }

    set_tent_pos_unchecked(&mut conn, tent, member, &bonfire_id, None, position)?;
    handle_moved_tents(tent, event_subject)
}
