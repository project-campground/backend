use campground_lexicon::chat::campground::permission::PermissionViewEmbedded;
use cds_schema::models::cds::{CampsiteMember, Role};
use diesel::Connection;
use rocket::{State, serde::json::Json};
use uuid::Uuid;

use crate::{
    api::chat::campground::permission::update_permission::{
        UpdatePermissionBody, has_invalid_flag, update_permission_in_database,
    },
    database::establish_connection,
    realtime::data::ReactiveSubject,
    types::{
        bonfire::HasBonfireReference, campsite::HasCampsiteReference, role::HasRoleReference,
        tent::HasTentReference,
    },
    xrpc::{auth::Authorization, error::XRPCError},
};

#[derive(FromForm)]
pub struct UpdateBonfirePermissionQuery<'a> {
    #[field(name = "campsite")]
    pub campsite_id: &'a str,

    #[field(name = "bonfire")]
    pub bonfire_id: &'a str,

    #[field(name = "role")]
    pub role_id: Uuid,
}
impl<'a> HasCampsiteReference<'a> for UpdateBonfirePermissionQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasBonfireReference<'a> for UpdateBonfirePermissionQuery<'a> {
    fn bonfire_id(&self) -> &'a str {
        self.bonfire_id
    }
}
impl<'a> HasRoleReference<'a> for UpdateBonfirePermissionQuery<'a> {
    fn role_id(&self) -> uuid::Uuid {
        self.role_id
    }
}

#[post(
    "/xrpc/chat.campground.permission.updatePermission?<query..>",
    data = "<body>",
    rank = 1
)]
pub async fn for_bonfire<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: UpdateBonfirePermissionQuery<'a>,
    body: Json<UpdatePermissionBody>,
) -> Result<Json<PermissionViewEmbedded>, XRPCError> {
    let UpdatePermissionBody { permissions } = body.into_inner();

    if has_invalid_flag(&permissions) {
        return Err(XRPCError::BadRequest(
            "Unexpected 0b01 to exist as a permission flag value. Only 0b10, 0b11 and 0b00 flag values are permitted".to_string(),
        ));
    }

    let (campsite, member) = query.campsite_membership(&auth)?;

    let (target_role, all_roles) = query.all_roles_and_selected()?;
    let bonfire = query.bonfire()?;

    let mut conn = establish_connection().unwrap();

    check_role_priority(&member, all_roles, &target_role)?;

    conn.transaction(|conn| {
        update_permission_in_database(
            conn,
            event_subject,
            campsite,
            member,
            &bonfire.id,
            None,
            None,
            Some(target_role.id),
            permissions,
        )
    })
}

#[derive(FromForm)]
pub struct UpdateTentPermissionQuery<'a> {
    #[field(name = "campsite")]
    pub campsite_id: &'a str,

    #[field(name = "tent", validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent_key: &'a str,

    #[field(name = "role")]
    pub role_id: Uuid,
}
impl<'a> HasCampsiteReference<'a> for UpdateTentPermissionQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasTentReference<'a> for UpdateTentPermissionQuery<'a> {
    fn tent_key(&self) -> &'a str {
        self.tent_key
    }
}
impl<'a> HasRoleReference<'a> for UpdateTentPermissionQuery<'a> {
    fn role_id(&self) -> uuid::Uuid {
        self.role_id
    }
}

#[post(
    "/xrpc/chat.campground.permission.updatePermission?<query..>",
    data = "<body>",
    rank = 2
)]
pub async fn for_tent<'a>(
    auth: Authorization<'a>,
    event_subject: &State<ReactiveSubject>,
    query: UpdateTentPermissionQuery<'a>,
    body: Json<UpdatePermissionBody>,
) -> Result<Json<PermissionViewEmbedded>, XRPCError> {
    let UpdatePermissionBody { permissions } = body.into_inner();

    if has_invalid_flag(&permissions) {
        return Err(XRPCError::BadRequest(
            "Unexpected 0b01 to exist as a permission flag value. Only 0b10, 0b11 and 0b00 flag values are permitted".to_string(),
        ));
    }

    let (campsite, member) = query.campsite_membership(&auth)?;

    let (target_role, all_roles) = query.all_roles_and_selected()?;
    let tent = query.tent()?;

    let mut conn = establish_connection().unwrap();

    check_role_priority(&member, all_roles, &target_role)?;

    conn.transaction(|conn| {
        update_permission_in_database(
            conn,
            event_subject,
            campsite,
            member,
            &tent.bonfire,
            Some(&tent.key),
            None,
            Some(target_role.id),
            permissions,
        )
    })
}

fn check_role_priority<'a>(
    member: &'a CampsiteMember,
    all_roles: Vec<Role>,
    target_role: &Role,
) -> Result<(), XRPCError> {
    let executor_roles = member
        .roles
        .iter()
        .filter_map(|x| x.clone())
        .collect::<Vec<_>>();

    let target_priority = target_role.priority;
    let executor_priority = all_roles
        .iter()
        .filter(|x| executor_roles.contains(&x.id))
        .min_by(|a, b| a.priority.cmp(&b.priority))
        .unwrap()
        .priority;

    // Smaller priority, the higher in the role list
    if executor_priority > target_priority {
        return Err(XRPCError::Forbidden(
            "Cannot update permissions of role that is higher in the role list than the all of the member's roles"
                .to_string(),
        ));
    }

    Ok(())
}
