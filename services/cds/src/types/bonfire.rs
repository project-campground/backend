use cds_schema::{models::cds::Bonfire, schema::cds::bonfire};
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};

use crate::{
    database::establish_connection, types::campsite::HasCampsiteReference, xrpc::error::XRPCError,
};

pub trait HasBonfireReference<'a>: HasCampsiteReference<'a> {
    fn bonfire_id(&self) -> &'a str;

    /// Fetches the tent from the query. It is assumed that membership has been checked already.
    fn bonfire(&self) -> Result<Bonfire, XRPCError> {
        let mut conn = establish_connection().unwrap();
        let bonfire_id = self.bonfire_id();
        let campsite_id = self.campsite_id();

        let bonfire = bonfire::table
            .filter(
                bonfire::id
                    .eq(bonfire_id)
                    .and(bonfire::campsite.eq(campsite_id)),
            )
            .first(&mut conn)?;

        Ok(bonfire)
    }
}

#[derive(FromForm)]
pub struct BonfireReferenceQuery<'a> {
    #[field(name = "bonfire")]
    pub bonfire_id: &'a str,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
}
impl<'a> HasCampsiteReference<'a> for BonfireReferenceQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasBonfireReference<'a> for BonfireReferenceQuery<'a> {
    fn bonfire_id(&self) -> &'a str {
        self.bonfire_id
    }
}
