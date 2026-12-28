use campground_lexicon::chat::campground::member::CampsiteLeftOutput;
use cds_schema::schema::cds;
use diesel::{Connection, ExpressionMethods, PgArrayExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    database::establish_connection,
    helpers::{api::handle_all_db_errors, ws::event_next_campsite_global},
    realtime::data::ReactiveSubject,
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[post("/xrpc/chat.campground.campsite.deleteCampsite?<query..>")]
pub async fn delete_campsite<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: CampsiteReferenceQuery<'a>,
) -> Result<Json<CampsiteLeftOutput>> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    if campsite.owner != member.actor {
        return Err(XRPCError::Forbidden(
            "Actor is not the owner of the campsite".to_string(),
        ));
    }

    let mut conn = establish_connection().unwrap();

    conn.transaction(|conn| {
        diesel::delete(cds::campsite::table)
            .filter(cds::campsite::id.eq(&campsite.id))
            .execute(conn)?;

        diesel::update(cds::actor::table)
            .filter(cds::actor::campsites.contains(vec![&campsite.id]))
            .set(cds::actor::campsites.eq(diesel::dsl::array_remove(
                cds::actor::campsites,
                &campsite.id,
            )))
            .execute(conn)
    })
    .map_err(handle_all_db_errors)?;

    let view = CampsiteLeftOutput {
        id: campsite.id.clone(),
    };

    event_next_campsite_global(event_subject, &campsite.id, "CampsiteLeft", &view);

    return Ok(Json(view));
}
