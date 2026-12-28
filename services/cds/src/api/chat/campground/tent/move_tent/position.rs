use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::{CampsiteMember, Tent};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::tent::move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
    database::establish_connection,
    realtime::data::ReactiveSubject,
    xrpc::error::{Result, XRPCError},
};

pub async fn move_tent_to_pos(
    member: &CampsiteMember,
    tent: &Tent,
    event_subject: &State<ReactiveSubject>,
    position: i32,
) -> Result<Json<TentViewBasic>, XRPCError> {
    let mut conn = establish_connection().unwrap();

    set_tent_pos_unchecked(
        &mut conn,
        tent,
        member,
        &tent.bonfire,
        tent.parent.as_deref(),
        position,
    )?;
    handle_moved_tents(tent, event_subject)
}
