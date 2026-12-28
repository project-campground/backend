use cds_schema::{
    models::cds::{Campsite, CampsiteMember, PermissionedRole, Role},
    schema::cds::{campsite, campsite_member, role},
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl, SelectableHelper,
};

use crate::{
    database::establish_connection,
    xrpc::{auth::Authorization, error::XRPCError},
};

pub trait HasCampsiteReference<'a> {
    /// Gets the ID of the campsite specified in the query. This is used primarily to make campsite_membership have less arguments and more natural.
    fn campsite_id(&self) -> &'a str;

    /// Gets the campsite referenced within the query.
    fn campsite<'b>(&self) -> Result<Campsite, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let campsite_id = self.campsite_id();

        // Necessary fetches. Other stuff will be outside joins
        let campsite = campsite::table
            .filter(campsite::id.eq(campsite_id))
            .first::<Campsite>(&mut conn)?;

        Ok(campsite)
    }
    /// Gets the campsite referenced within the query and fetches the actor who used the HTTP route.
    fn campsite_membership<'b>(
        &self,
        auth: &'b Authorization<'b>,
    ) -> Result<(Campsite, CampsiteMember), XRPCError> {
        let campsite_id = self.campsite_id();
        let mut conn = establish_connection().unwrap();

        // Necessary fetches. Other stuff will be outside joins
        let (campsite, campsite_member) = campsite::table
            .filter(campsite::id.eq(campsite_id))
            .left_join(
                campsite_member::table.on(campsite_member::campsite
                    .eq(campsite::id)
                    .and(campsite_member::actor.eq(&auth.actor_did))),
            )
            .first::<(Campsite, Option<CampsiteMember>)>(&mut conn)?;

        if campsite_member.is_none() {
            return Err(XRPCError::Forbidden(
                "Member not part of the campsite".to_string(),
            ));
        }

        Ok((campsite, campsite_member.unwrap()))
    }
    fn roles(&self) -> Result<Vec<Role>, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let campsite_id = self.campsite_id();

        Ok(role::table
            .filter(role::campsite.eq(campsite_id))
            .load::<Role>(&mut conn)?)
    }
    fn permissioned_roles(&self) -> Result<Vec<PermissionedRole>, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let campsite_id = self.campsite_id();

        Ok(role::table
            .filter(role::campsite.eq(campsite_id))
            .select(PermissionedRole::as_select())
            .load::<PermissionedRole>(&mut conn)?)
    }
}

#[derive(FromForm)]
pub struct CampsiteReferenceQuery<'a> {
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for CampsiteReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}

#[derive(FromForm)]
pub struct CampsiteItemListQuery<'a> {
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
    #[field(default = 50, validate = range(1..=100).or_else(msg!("Expected the limit to be between (and including) 1 and 100")))]
    pub limit: i64,
    #[field(default = 0, validate = range(0..).or_else(msg!("Expected offset to be non-negative")))]
    pub offset: i64,
}
impl<'a> HasCampsiteReference<'a> for CampsiteItemListQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
