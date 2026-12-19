use campground_lexicon::chat::campground::tent::TentViewInList;
use cds_schema::models::cds::Tent;
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    helpers::tent::{DatabaseType, TentType},
    xrpc::error::Result,
};

pub async fn get_tents(campsite_id: &str, bonfire_id: &str) -> Result<Json<Vec<TentViewInList>>> {
    let mut conn = establish_connection().unwrap();

    let tents = crate::schema::cds::tent::table
        .filter(
            crate::schema::cds::tent::campsite
                .eq(campsite_id)
                .and(crate::schema::cds::tent::bonfire.eq(bonfire_id)),
        )
        .load::<Tent>(&mut conn)
        .expect("Error loading tents")
        .iter()
        .map(|tent| TentViewInList {
            key: tent.key.clone(),
            parent: tent.parent.clone(),
            name: tent.name.clone(),
            description: tent.description.clone(),
            r#type: TentType::from_database(&tent.r#type).to_string(),
            position: tent.priority,
            permissions: vec![],
        })
        .collect::<Vec<_>>();

    return Ok(Json(tents));
}
