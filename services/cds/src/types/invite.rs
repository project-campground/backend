use cds_schema::{
    models::cds::{Actor, Campsite, CampsiteInvite, Profile},
    schema::cds::{actor, campsite, campsite_invite, profile},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::{
    database::establish_connection, types::campsite::HasCampsiteReference, xrpc::error::XRPCError,
};

pub trait HasInviteReference<'a>: HasCampsiteReference<'a> {
    fn invite_id(&self) -> Uuid;

    /// Fetches the tent from the query. It is assumed that membership has been checked already.
    fn invite(&self) -> Result<(CampsiteInvite, Campsite), XRPCError> {
        let mut conn = establish_connection().unwrap();
        let invite_id = self.invite_id();
        let campsite_id = self.campsite_id();

        let invite = campsite_invite::table
            .filter(
                campsite_invite::id
                    .eq(invite_id)
                    .and(campsite_invite::campsite.eq(campsite_id)),
            )
            .inner_join(campsite::table.on(campsite::id.eq(campsite_invite::campsite)))
            .first(&mut conn)?;

        Ok(invite)
    }
    /// Fetches the tent from the query. It is assumed that membership has been checked already.
    fn invite_and_author(&self) -> Result<(CampsiteInvite, Actor, Option<Profile>), XRPCError> {
        let mut conn = establish_connection().unwrap();
        let invite_id = self.invite_id();
        let campsite_id = self.campsite_id();

        let invites = campsite_invite::table
            .filter(
                campsite_invite::id
                    .eq(invite_id)
                    .and(campsite_invite::campsite.eq(campsite_id)),
            )
            .inner_join(actor::table.on(actor::did.eq(campsite_invite::created_by)))
            .left_join(profile::table.on(profile::actor.eq(campsite_invite::created_by)))
            .first(&mut conn)?;

        Ok(invites)
    }
}

#[derive(FromForm)]
pub struct InviteReferenceQuery<'a> {
    #[field(name = "invite")]
    pub invite_id: Uuid,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for InviteReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasInviteReference<'a> for InviteReferenceQuery<'a> {
    fn invite_id(&self) -> Uuid {
        self.invite_id
    }
}
