use campground_lexicon::chat::campground::role::RoleViewBasic;
use cds_schema::{
    models::cds::CampsiteMember,
    schema::cds::{campsite_member, permission, role},
};
use diesel::{Connection, ExpressionMethods, PgArrayExpressionMethods, RunQueryDsl};
use rocket::{State, serde::json::Json};

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable},
        },
        ws::event_next_campsite,
    },
    realtime::data::ReactiveSubject,
    types::{
        campsite::HasCampsiteReference,
        role::{HasRoleReference, RoleReferenceQuery},
    },
    views::roles::{CampsiteRoleFlag, ensure_no_higher_role, role_view_basic},
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[post("/xrpc/chat.campground.role.deleteRole?<query..>")]
pub async fn delete_role<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: RoleReferenceQuery<'a>,
) -> Result<Json<RoleViewBasic>> {
    let mut conn = establish_connection().unwrap();

    let (campsite, member) = query.campsite_membership(&auth)?;
    let (given_role, all_roles) = query.all_roles_and_selected()?;

    if given_role.flags & CampsiteRoleFlag::DEFAULT_ROLE != 0 {
        return Err(XRPCError::Forbidden(
            "Cannot delete default role".to_string(),
        ));
    }

    ensure_no_higher_role(
        auth.actor_did == campsite.owner,
        &mut all_roles.clone(),
        given_role.priority,
        &member.roles,
    )?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| permission
                .fetch_roles()
                .has_permissions(PermissionFlag::MANAGE_ROLES))?
    );

    conn.transaction(|conn| {
        diesel::delete(role::table)
            .filter(role::id.eq(given_role.id))
            .execute(conn)?;
        diesel::delete(permission::table)
            .filter(permission::role.eq(given_role.id))
            .execute(conn)?;
        diesel::update(campsite_member::table)
            .filter(campsite_member::roles.contains(vec![given_role.id]))
            .set(campsite_member::roles.eq(diesel::dsl::array_remove(
                campsite_member::roles,
                given_role.id,
            )))
            .load::<CampsiteMember>(conn)
    })
    .map_err(handle_all_db_errors)?;

    let view = role_view_basic(&given_role);
    event_next_campsite(event_subject, &campsite.id, 0, "RoleDeleted", &view);

    return Ok(Json(view));
}
