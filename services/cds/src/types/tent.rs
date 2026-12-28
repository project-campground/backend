use cds_schema::{models::cds::Tent, schema::cds::tent};
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};

use crate::{
    database::establish_connection, types::campsite::HasCampsiteReference, xrpc::error::XRPCError,
};

pub trait HasTentReference<'a>: HasCampsiteReference<'a> {
    fn tent_key(&self) -> &'a str;

    /// Fetches the tent from the query. It is assumed that membership has been checked already.
    fn tent(&self) -> Result<Tent, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let tent_key = self.tent_key();
        let campsite_id = self.campsite_id();

        let tent = tent::table
            .filter(tent::key.eq(tent_key).and(tent::campsite.eq(campsite_id)))
            .first(&mut conn)?;

        Ok(tent)
    }
}

#[derive(FromForm)]
pub struct TentReferenceQuery<'a> {
    #[field(name = "tent", validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent_key: &'a str,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for TentReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasTentReference<'a> for TentReferenceQuery<'a> {
    fn tent_key(&self) -> &'a str {
        self.tent_key
    }
}
