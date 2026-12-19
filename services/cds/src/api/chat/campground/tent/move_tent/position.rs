use campground_lexicon::chat::campground::tent::TentViewBasic;
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::tent::move_tent::util::{handle_moved_tents, set_tent_pos_unchecked},
    database::establish_connection,
    realtime::data::ReactiveSubject,
    xrpc::{
        campsite::TentInfo,
        error::{Result, XRPCError},
    },
};

pub async fn move_tent_to_pos(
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
            auth.tent.parent.as_deref(),
            position,
        )?,
    )
}
