use campground_lexicon::chat::campground::tent::TentViewBasic;
use cds_schema::{
    models::cds::{Bonfire, Tent},
    schema::cds,
};
use chrono::Utc;
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    api::chat::campground::tent::util::ensure_can_hoist,
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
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
    key: String,
    name: String,
    description: String,
    parent: Option<String>,
    r#type: Nsid,
    position: i32,
    #[serde(default)]
    hoist: bool,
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
        key,
        name,
        description,
        parent,
        r#type,
        position,
        hoist,
    } = &body.into_inner();

    validate_length! {
        key in 3..32
    }
    validate_length! {
        name in 3..48
    }
    validate_length! {
        description in ..200
    }

    let mut conn = establish_connection().unwrap();

    cds::bonfire::table
        .filter(
            cds::bonfire::id
                .eq(bonfire_id)
                .and(cds::bonfire::campsite.eq(campsite_id)),
        )
        .first::<Bonfire>(&mut conn)
        .map_err(handle_select_first_error)?;

    if *hoist {
        ensure_can_hoist(&mut conn, &auth.campsite.id, &auth.bonfire.id)?;
    }

    let additional_expected_permissions = if *hoist {
        PermissionFlag::MANAGE_TENTS
    } else {
        0
    };

    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &auth.campsite.id,
                bonfire_id,
                parent.as_deref()
            )
            .has_permissions(
                PermissionFlag::VIEW_TENT
                    | PermissionFlag::CREATE_TENTS
                    | additional_expected_permissions
            ))?
    );

    let current_date = Utc::now().naive_utc();

    let tents = &diesel::insert_into(crate::schema::cds::tent::table)
        .values(Tent {
            key: key.clone(),
            campsite: campsite_id.to_string(),
            bonfire: bonfire_id.to_string(),
            parent: parent.clone(),
            name: name.clone(),
            description: description.clone(),
            r#type: TentType::to_database(r#type.into()).to_string(),
            priority: *position,
            created_by: auth.actor.did.clone(),
            created_at: current_date,
            updated_by: auth.actor.did.clone(),
            updated_at: current_date,
            hoist: *hoist,
        })
        .load::<Tent>(&mut conn)
        .map_err(handle_select_first_error)?;

    let first_tent = tents.first().unwrap();

    let tent_view = tent_view_basic(&first_tent);

    event_next_tent(event_subject, &first_tent, false, "TentCreated", &tent_view);

    return Ok(Json(tent_view));
}
