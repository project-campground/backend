use campground_lexicon::chat::campground::member::ModifyMemberRolesOutput;
use cds_schema::{models::cds::CampsiteMember, schema::cds::campsite_member};
use diesel::pg::expression::dsl::array_remove;
use diesel::{BoolExpressionMethods, ExpressionMethods, PgArrayExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    api::chat::campground::role::add_member_role::ModifyMemberRoleBody,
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
    validate_length,
    views::roles::{CampsiteRoleFlag, ensure_no_higher_role, role_view_basic},
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[post(
    "/xrpc/chat.campground.role.removeMemberRoles?<query..>",
    data = "<body>"
)]
pub async fn remove_member_role<'a>(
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

    // Make sure the role exists
    let (given_role, all_roles) = query.all_roles_and_selected()?;

    if given_role.flags & CampsiteRoleFlag::DEFAULT_ROLE != 0 {
        return Err(XRPCError::Forbidden(
            "Cannot remove default role from a member".to_string(),
        ));
    }

    ensure_no_higher_role(
        campsite.owner == auth.actor_did,
        &mut all_roles.clone(),
        given_role.priority,
        &member.roles,
    )?;

    let mut conn = establish_connection().unwrap();
    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::GIVE_ROLES))?
    );

    let updated_members = diesel::update(campsite_member::table)
        .filter(
            campsite_member::campsite
                .eq(&campsite.id)
                .and(campsite_member::actor.eq_any(member_ids))
                .and(campsite_member::roles.contains(vec![given_role.id])),
        )
        .set((
            // Stuff changed
            campsite_member::roles.eq(array_remove(campsite_member::roles, given_role.id)),
        ))
        .load::<CampsiteMember>(&mut conn)
        .map_err(handle_select_first_error)?;

    let member_ids = updated_members
        .iter()
        .map(|x| x.actor.clone())
        .collect::<Vec<String>>();

    let output = ModifyMemberRolesOutput {
        role: role_view_basic(&given_role),
        members: member_ids.clone(),
    };

    event_next(event_subject, "MemberRolesRemoved", &output, |payload| {
        ReactiveSubjectData::MemberRolesModified {
            campsite_id: campsite.id.clone(),
            actors: member_ids.clone(),
            role_id: given_role.id,
            permissions_are_empty: given_role.permissions == 0,
            removed: true,
            binary: payload,
        }
    });

    return Ok(Json(output));
}
