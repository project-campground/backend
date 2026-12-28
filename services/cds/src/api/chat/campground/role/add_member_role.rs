use campground_lexicon::chat::campground::member::ModifyMemberRolesOutput;
use cds_schema::{models::cds::CampsiteMember, schema::cds::campsite_member};
use diesel::dsl::not;
use diesel::{BoolExpressionMethods, ExpressionMethods, PgArrayExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::validate_length;
use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_select_first_error,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next,
    },
    realtime::data::{ReactiveSubject, ReactiveSubjectData},
    types::{
        campsite::HasCampsiteReference,
        role::{HasRoleReference, RoleReferenceQuery},
    },
    views::roles::{ensure_no_higher_role, role_view_basic},
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct ModifyMemberRoleBody {
    pub member_ids: Vec<String>,
}

#[post("/xrpc/chat.campground.role.addMemberRoles?<query..>", data = "<body>")]
pub async fn add_member_role<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: RoleReferenceQuery<'a>,
    body: Json<ModifyMemberRoleBody>,
) -> Result<Json<ModifyMemberRolesOutput>> {
    let ModifyMemberRoleBody { member_ids } = &body.into_inner();

    validate_length! {
        member_ids in 1..100
    }

    let (campsite, member) = query.campsite_membership(&auth)?;
    let (given_role, all_roles) = query.all_roles_and_selected()?;

    ensure_no_higher_role(
        campsite.owner == auth.actor_did,
        &mut all_roles.clone(),
        given_role.priority,
        &member.roles,
    )?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::GIVE_ROLES))?
    );

    let mut conn = establish_connection().unwrap();

    let updated_members = diesel::update(campsite_member::table)
        .filter(
            campsite_member::campsite
                .eq(&campsite.id)
                .and(campsite_member::actor.eq_any(member_ids))
                .and(not(campsite_member::roles.contains(vec![given_role.id]))),
        )
        .set((
            // Stuff changed
            campsite_member::roles.eq(campsite_member::roles.concat(vec![&given_role.id])),
        ))
        .load::<CampsiteMember>(&mut conn)
        .map_err(handle_select_first_error)?;

    let member_ids = updated_members
        .iter()
        .map(|x| x.actor.clone())
        .collect::<Vec<String>>();
    let role_view = role_view_basic(&given_role);
    let output = ModifyMemberRolesOutput {
        role: role_view.clone(),
        members: member_ids.clone(),
    };

    event_next(event_subject, "MemberRolesAdded", &output, |payload| {
        ReactiveSubjectData::MemberRolesModified {
            campsite_id: campsite.id.clone(),
            actors: member_ids.clone(),
            role_id: given_role.id,
            permissions_are_empty: given_role.permissions == 0,
            removed: false,
            binary: payload,
        }
    });

    return Ok(Json(output));
}
