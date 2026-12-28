use campground_lexicon::chat::campground::invite::CampsiteInviteViewCampsite;
use cds_schema::{models::cds::CampsiteInvite, schema::cds::campsite_invite};
use chrono::{NaiveDateTime, Utc};
use diesel::RunQueryDsl;
use rocket::{State, serde::json::Json};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    realtime::data::ReactiveSubject,
    types::campsite::{CampsiteReferenceQuery, HasCampsiteReference},
    views::invites::campsite_invite_view_campsite,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct CreateInviteBody {
    expires_at: Option<NaiveDateTime>,
    allowed_amount: Option<i32>,
}

#[post("/xrpc/chat.campground.invite.createInvite?<query..>", data = "<body>")]
pub async fn create_invite<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: CampsiteReferenceQuery<'a>,
    body: Json<CreateInviteBody>,
) -> Result<Json<CampsiteInviteViewCampsite>> {
    let inner_body = &body.into_inner();
    let current_date = Utc::now().naive_utc();
    if inner_body
        .allowed_amount
        .map_or(false, |x| x < 1 || x > 1000)
    {
        return Err(XRPCError::BadRequest("Expected 'allowedAmount' property to be an integer between 1 and 1000. Create invite without 'allowedAmount' for infinite invite".to_string()));
    } else if inner_body.expires_at.map_or(false, |x| x < current_date) {
        return Err(XRPCError::BadRequest(
            "Expected 'expires_at' property to not result in already expired invite".to_string(),
        ));
    }

    let (campsite, member) = query.campsite_membership(&auth)?;
    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::CREATE_INVITES))?
    );

    let mut conn = establish_connection().unwrap();
    let (actor, profile) = auth.profile()?;

    let invite = &diesel::insert_into(campsite_invite::table)
        .values(CampsiteInvite {
            id: Uuid::new_v4(),
            campsite: campsite.id.clone(),
            allowed_uses: inner_body.allowed_amount,
            expires_at: inner_body.expires_at,
            created_by: actor.did.clone(),
            created_at: current_date,
            used: 0,
        })
        .get_result::<CampsiteInvite>(&mut conn)
        .map_err(handle_select_first_error)?;

    let campsite_invite_view = campsite_invite_view_campsite(invite, profile.as_ref(), &actor);

    event_next_campsite(
        event_subject,
        &campsite.id,
        PermissionFlag::MANAGE_INVITES,
        "InviteCreated",
        &campsite_invite_view,
    );

    return Ok(Json(campsite_invite_view));
}
