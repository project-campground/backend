use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile, TentRecord},
    schema::cds::{actor, campsite_member, profile, tent_record},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};

use crate::{
    database::establish_connection,
    types::{campsite::HasCampsiteReference, nsid::Nsid, tent::HasTentReference},
    xrpc::error::XRPCError,
};

pub trait HasTentRecordReference<'a>: HasTentReference<'a> {
    fn record_collection(&self) -> Nsid;
    fn record_key(&self) -> &'a str;

    /// Fetches the record from the query with its author. It is assumed that membership has been checked already.
    fn record_with_author(
        &self,
    ) -> Result<
        (
            TentRecord,
            Option<CampsiteMember>,
            Option<Profile>,
            Option<Actor>,
        ),
        XRPCError,
    > {
        let mut conn = establish_connection().unwrap();
        let record_collection = self.record_collection();
        let record_key = self.record_key();
        let tent_key = self.tent_key();
        let campsite_id = self.campsite_id();

        let tent_record = tent_record::table
            .filter(
                tent_record::key
                    .eq(record_key)
                    .and(tent_record::collection.eq(&record_collection.to_string()))
                    .and(tent_record::tent.eq(tent_key))
                    .and(tent_record::campsite.eq(campsite_id)),
            )
            .left_join(
                campsite_member::table.on(tent_record::created_by
                    .eq(campsite_member::actor)
                    .and(tent_record::campsite.eq(campsite_member::campsite))),
            )
            .left_join(profile::table.on(tent_record::created_by.eq(profile::actor)))
            .left_join(actor::table.on(tent_record::created_by.eq(actor::did)))
            .first::<(
                TentRecord,
                Option<CampsiteMember>,
                Option<Profile>,
                Option<Actor>,
            )>(&mut conn)?;

        Ok(tent_record)
    }
}

#[derive(FromForm)]
pub struct TentRecordReferenceQuery<'a> {
    #[field(name = "key", validate = len(3..=32).or_else(msg!("Record keys can only be strings length of 3 to 48 symbols")))]
    pub record_key: &'a str,
    #[field(name = "collection")]
    pub collection: Nsid,
    #[field(name = "tent", validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent_key: &'a str,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for TentRecordReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasTentReference<'a> for TentRecordReferenceQuery<'a> {
    fn tent_key(&self) -> &'a str {
        self.tent_key
    }
}
impl<'a> HasTentRecordReference<'a> for TentRecordReferenceQuery<'a> {
    fn record_key(&self) -> &'a str {
        self.record_key
    }
    fn record_collection(&self) -> Nsid {
        self.collection.clone()
    }
}
