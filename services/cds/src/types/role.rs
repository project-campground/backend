use cds_schema::{models::cds::Role, schema::cds::role};
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::{
    database::establish_connection, types::campsite::HasCampsiteReference, xrpc::error::XRPCError,
};

pub trait HasRoleReference<'a>: HasCampsiteReference<'a> {
    fn role_id(&self) -> Uuid;

    /// Fetches the tent from the query. It is assumed that membership has been checked already.
    #[allow(unused)]
    fn role(&self) -> Result<Role, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let role_id = self.role_id();
        let campsite_id = self.campsite_id();

        let role = role::table
            .filter(role::id.eq(role_id).and(role::campsite.eq(campsite_id)))
            .first(&mut conn)?;

        Ok(role)
    }
    fn all_roles_and_selected(&self) -> Result<(Role, Vec<Role>), XRPCError> {
        let mut conn = establish_connection().unwrap();
        let role_id = self.role_id();
        let campsite_id = self.campsite_id();

        let roles = role::table
            .filter(role::campsite.eq(campsite_id))
            .load::<Role>(&mut conn)?;
        let selected_role = roles
            .iter()
            .find(|role| role.id == role_id)
            .ok_or(XRPCError::NotFound)?
            .clone();

        Ok((selected_role, roles))
    }
}

#[derive(FromForm)]
pub struct RoleReferenceQuery<'a> {
    #[field(name = "role")]
    pub role_id: Uuid,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for RoleReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasRoleReference<'a> for RoleReferenceQuery<'a> {
    fn role_id(&self) -> Uuid {
        self.role_id
    }
}
