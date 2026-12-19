use campground_lexicon::chat::campground::member::ModifyMemberRolesOutput;
use cds_schema::{
    models::cds::{CampsiteMember, Role},
    schema::cds::{campsite_member, role},
};
use diesel::pg::expression::dsl::array_remove;
use diesel::{
    BoolExpressionMethods, ExpressionMethods, PgArrayExpressionMethods, QueryDsl, RunQueryDsl,
};
use rocket::{State, serde::json::Json};
use serde::Deserialize;

use crate::{
    api::chat::campground::query::RoleReferenceQuery,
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
    views::roles::{CampsiteRoleFlag, ensure_no_higher_role, role_view_basic},
    xrpc::{
        campsite::CampsiteInfo,
        error::{Result, XRPCError},
    },
};

#[derive(Deserialize)]
#[serde(crate = "rocket::serde", rename_all = "camelCase")]
pub struct RemoveMemberRoleBody {
    member_ids: Vec<String>,
}

#[post(
    "/xrpc/chat.campground.role.removeMemberRoles?<query..>",
    data = "<body>"
)]
pub async fn remove_member_role<'a>(
    auth: CampsiteInfo<'a>,
    event_subject: &State<ReactiveSubject>,
    query: RoleReferenceQuery<'a>,
    body: Json<RemoveMemberRoleBody>,
) -> Result<Json<ModifyMemberRolesOutput>> {
    let inner_body = &body.into_inner();
    let member_ids_length = inner_body.member_ids.len();
    if member_ids_length < 1 || member_ids_length > 100 {
        return Err(XRPCError::BadRequest(
            "Expected 'member_ids' property to have an array of length 1 to 100".to_string(),
        ));
    }

    let mut conn = establish_connection().unwrap();

    // Make sure the role exists
    let all_roles = role::table
        .filter(role::campsite.eq(query.campsite))
        .load::<Role>(&mut conn)
        .map_err(handle_select_first_error)?;

    let given_role = all_roles.iter().find(|x| x.id == query.role);
    if given_role.is_none() {
        return Err(XRPCError::NotFound);
    }

    let given_role = given_role.unwrap();

    if given_role.flags & CampsiteRoleFlag::DEFAULT_ROLE != 0 {
        return Err(XRPCError::Forbidden(
            "Cannot remove default role from a member".to_string(),
        ));
    }

    ensure_no_higher_role(
        auth.campsite.owner == auth.actor.did,
        &mut all_roles.clone(),
        given_role.priority,
        auth.member.roles.clone(),
    )?;
    expect_permission!(
        PermissionCheck::member(&auth.member)
            .is_owner(&auth.campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::GIVE_ROLES))?
    );

    let updated_members = diesel::update(campsite_member::table)
        .filter(
            campsite_member::campsite
                .eq(query.campsite)
                .and(campsite_member::actor.eq_any(inner_body.member_ids.clone()))
                .and(campsite_member::roles.contains(vec![given_role.id])),
        )
        .set((
            // Stuff changed
            campsite_member::roles.eq(array_remove(campsite_member::roles, query.role)),
        ))
        .load::<CampsiteMember>(&mut conn)
        .map_err(handle_select_first_error)?;

    let member_ids = updated_members
        .iter()
        .map(|x| x.actor.clone())
        .collect::<Vec<String>>();
    let role_view = role_view_basic(given_role);
    let output = ModifyMemberRolesOutput {
        role: role_view.clone(),
        members: member_ids.clone(),
    };

    event_next(event_subject, "MemberRolesRemoved", &output, |payload| {
        ReactiveSubjectData::MemberRolesModified {
            campsite_id: query.campsite.to_string(),
            actors: member_ids.clone(),
            role_id: given_role.id,
            permissions_are_empty: given_role.permissions == 0,
            removed: true,
            binary: payload,
        }
    });

    return Ok(Json(output));
}
