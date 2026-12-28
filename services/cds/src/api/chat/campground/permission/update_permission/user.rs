use campground_lexicon::chat::campground::permission::PermissionViewEmbedded;
use cds_schema::models::cds::{CampsiteMember, PermissionedRole};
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
        bonfire::HasBonfireReference, campsite::HasCampsiteReference, member::HasMemberReference,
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

    pub actor: &'a str,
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
impl<'a> HasMemberReference<'a> for UpdateBonfirePermissionQuery<'a> {
    fn member_did(&self) -> &'a str {
        self.actor
    }
}

#[post(
    "/xrpc/chat.campground.permission.updatePermission?<query..>",
    data = "<body>",
    rank = 3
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

    let (target_member, _, _) = query.member()?;
    let bonfire = query.bonfire()?;
    let roles = query.permissioned_roles()?;

    let mut conn = establish_connection().unwrap();

    check_role_priority(&member, &roles, &target_member)?;

    conn.transaction(|conn| {
        update_permission_in_database(
            conn,
            event_subject,
            campsite,
            member,
            &bonfire.id,
            None,
            Some(&target_member.actor),
            None,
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

    pub actor: &'a str,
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
impl<'a> HasMemberReference<'a> for UpdateTentPermissionQuery<'a> {
    fn member_did(&self) -> &'a str {
        self.actor
    }
}

#[post(
    "/xrpc/chat.campground.permission.updatePermission?<query..>",
    data = "<body>",
    rank = 4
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

    let (target_member, _, _) = query.member()?;
    let tent = query.tent()?;

    let mut conn = establish_connection().unwrap();

    let roles = query.permissioned_roles()?;

    check_role_priority(&member, &roles, &target_member)?;

    conn.transaction(|conn| {
        update_permission_in_database(
            conn,
            event_subject,
            campsite,
            member,
            &tent.bonfire,
            Some(&tent.key),
            Some(&target_member.actor),
            None,
            permissions,
        )
    })
}

fn check_role_priority<'a>(
    member: &'a CampsiteMember,
    roles: &Vec<PermissionedRole>,
    target_member: &'a CampsiteMember,
) -> Result<(), XRPCError> {
    let target_priority = get_member_priority(roles, &target_member.roles);
    let executor_priority = get_member_priority(roles, &member.roles);

    // Smaller priority, the higher in the role list
    if executor_priority > target_priority {
        return Err(XRPCError::Forbidden(
            "Cannot update permissions of member that is higher in the role list than the current member"
                .to_string(),
        ));
    }

    Ok(())
}

pub fn get_member_priority(
    role_priorities: &Vec<PermissionedRole>,
    roles: &Vec<Option<Uuid>>,
) -> i32 {
    role_priorities
        .iter()
        .filter(|x| roles.contains(&Some(x.id)))
        .map(|x| x.priority)
        .min()
        .unwrap_or(i32::MAX)
}
