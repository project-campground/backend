use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::models::cds::{Bonfire, Tent};
use chrono::Utc;
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::{handle_all_db_errors, handle_select_first_error},
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
        tent::{DatabaseType, TentType},
        ws::event_next_tent,
    },
    realtime::data::ReactiveSubject,
    types::nsid::Nsid,
    validate_length,
    views::tents::tent_view_basic,
    xrpc::{
        campsite::BonfireInfo,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct CreateTentBody {
    name: String,
    description: String,
    parent_id: Option<Uuid>,
    r#type: Nsid,
    position: i32,
}

#[post(
    "/xrpc/chat.campground.tent.createTent?<campsite_id>&<bonfire_id>",
    data = "<body>"
)]
pub async fn create_tent(
    auth: BonfireInfo<'_>,
    event_subject: &State<ReactiveSubject>,
    campsite_id: &str,
    bonfire_id: &str,
    body: Json<CreateTentBody>,
) -> Result<Json<TentViewBasic>> {
    let CreateTentBody {
        name,
        description,
        parent_id,
        r#type,
        position,
    } = &body.into_inner();

    validate_length! {
        name in 3..48
    }
    validate_length! {
        description in ..200
    }

    let mut conn = establish_connection().unwrap();

    crate::schema::cds::bonfire::table
        .filter(
            crate::schema::cds::bonfire::id
                .eq(bonfire_id)
                .and(crate::schema::cds::bonfire::campsite.eq(campsite_id)),
        )
        .first::<Bonfire>(&mut conn)
        .map_err(handle_select_first_error)?;

    let existing_tent_count = crate::schema::cds::tent::table
        .filter(crate::schema::cds::tent::campsite.eq(campsite_id))
        .count()
        .first::<i64>(&mut conn)
        .map_err(handle_all_db_errors)?;

    if existing_tent_count >= 200 {
        return Err(XRPCError::Forbidden(
            "Cannot create more than 200 tents in a campsite".to_string(),
        ));
    }

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                bonfire_id,
                None
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    let current_date = Utc::now().naive_utc();

    let tents = &diesel::insert_into(crate::schema::cds::tent::table)
        .values(Tent {
            id: Uuid::new_v4(),
            campsite: campsite_id.to_string(),
            bonfire: bonfire_id.to_string(),
            parent: parent_id.clone(),
            name: name.clone(),
            description: description.clone(),
            r#type: TentType::to_database(r#type.into()).to_string(),
            priority: *position,
            created_by: auth.actor.did.clone(),
            created_at: current_date,
            updated_by: auth.actor.did.clone(),
            updated_at: current_date,
        })
        .load::<Tent>(&mut conn)
        .map_err(handle_select_first_error)?;

    let first_tent = tents.first().unwrap();

    let tent_view = tent_view_basic(&first_tent);

    event_next_tent(event_subject, &first_tent, false, "TentCreated", &tent_view);

    return Ok(Json(tent_view));
}
