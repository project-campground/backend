use cds_schema::{
    models::cds::{Actor, CampsiteBan, CampsiteMember, Profile},
    schema::cds::{actor, campsite_member, member_ban, profile},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};

use crate::{
    database::establish_connection, types::campsite::HasCampsiteReference, xrpc::error::XRPCError,
};

pub trait HasMemberReference<'a>: HasCampsiteReference<'a> {
    fn member_did(&self) -> &'a str;

    /// Fetches the member from the query. It is assumed that membership has been checked already.
    fn member(&self) -> Result<(CampsiteMember, Option<Profile>, Actor), XRPCError> {
        let mut conn = establish_connection().unwrap();
        let member_did = self.member_did();
        let campsite_id = self.campsite_id();

        let tuple = campsite_member::table
            .filter(
                campsite_member::actor
                    .eq(member_did)
                    .and(campsite_member::campsite.eq(campsite_id)),
            )
            .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
            .inner_join(actor::table.on(actor::did.eq(campsite_member::actor)))
            .first::<(CampsiteMember, Option<Profile>, Actor)>(&mut conn)?;

        Ok(tuple)
    }
    /// Fetches the member from the query. It is assumed that membership has been checked already.
    fn member_ban(&self) -> Result<(CampsiteBan, Option<Profile>, Actor), XRPCError> {
        let mut conn = establish_connection().unwrap();
        let member_did = self.member_did();
        let campsite_id = self.campsite_id();

        let tuple = member_ban::table
            .filter(
                member_ban::target
                    .eq(member_did)
                    .and(member_ban::campsite.eq(campsite_id)),
            )
            .left_join(profile::table.on(profile::actor.eq(member_ban::target)))
            .inner_join(actor::table.on(actor::did.eq(member_ban::target)))
            .first::<(CampsiteBan, Option<Profile>, Actor)>(&mut conn)?;

        Ok(tuple)
    }
}

#[derive(FromForm)]
pub struct MemberReferenceQuery<'a> {
    #[field(name = "actor")]
    pub actor: &'a str,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for MemberReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasMemberReference<'a> for MemberReferenceQuery<'a> {
    fn member_did(&self) -> &'a str {
        self.actor
    }
}

#[derive(FromForm)]
pub struct MemberListReferenceQuery<'a> {
    #[field(name = "actors", validate = len(1..=25).or_else(msg!("Cannot list more than 25 members")))]
    pub actors: Vec<&'a str>,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for MemberListReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
