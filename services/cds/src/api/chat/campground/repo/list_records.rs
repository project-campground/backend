#![allow(unused_variables)]
use campground_lexicon::chat::campground::records::RecordViewBasic;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile, TentRecord},
    schema::cds::{actor, campsite_member, profile, tent_record},
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, IntoSql, JoinOnDsl, QueryDsl, RunQueryDsl,
    sql_types::Bool,
};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::{
        api::handle_all_db_errors,
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
    },
    types::{campsite::HasCampsiteReference, tent::HasTentReference},
    views::records::record_view_basic,
    xrpc::{auth::Authorization, error::Result},
};

#[derive(FromForm)]
pub struct ListRecordsQuery<'a> {
    // Don't have too different many collections to search for. If it's necessary, search for all collections
    #[field(default = vec![], validate = len(..=10).or_else(msg!("Expected the amount of collections to be between 0 and 10")))]
    pub collections: Vec<&'a str>,

    // Could be ..=self.limit, but there might be deleted keys that the client might look for as well
    #[field(default = vec![], validate = len(..=100).or_else(msg!("Expected the amount of keys to be between 0 and 100")))]
    pub keys: Vec<&'a str>,

    #[field(name = "tent", validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent_key: &'a str,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,

    #[field(default = 50, validate = range(1..=100).or_else(msg!("Expected the limit to be between (and including) 1 and 100")))]
    pub limit: i64,
    #[field(default = 0, validate = range(0..).or_else(msg!("Expected offset to be non-negative")))]
    pub offset: i64,
}
impl<'a> HasCampsiteReference<'a> for ListRecordsQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}
impl<'a> HasTentReference<'a> for ListRecordsQuery<'a> {
    fn tent_key(&self) -> &'a str {
        self.tent_key
    }
}

#[get("/xrpc/chat.campground.repo.listRecords?<query..>")]
pub async fn list_records<'a>(
    auth: Authorization<'a>,
    query: ListRecordsQuery<'a>,
) -> Result<Json<Vec<RecordViewBasic>>> {
    let (campsite, member) = query.campsite_membership(&auth)?;
    let tent = query.tent()?;

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &campsite.id,
                &tent.bonfire,
                Some(&tent.key)
            )
            .has_permissions(PermissionFlag::VIEW_TENT))?
    );

    let mut conn = establish_connection().unwrap();

    let records = tent_record::table
        .order_by(tent_record::created_at.desc())
        .limit(query.limit)
        .offset(query.offset)
        .filter(
            tent_record::tent
                .eq(&tent.key)
                .and(tent_record::campsite.eq(&campsite.id))
                .and(
                    query
                        .keys
                        .is_empty()
                        .as_sql::<Bool>()
                        .or(tent_record::key.eq_any(query.keys)),
                )
                .and(
                    query
                        .collections
                        .is_empty()
                        .as_sql::<Bool>()
                        .or(tent_record::collection.eq_any(query.collections)),
                ),
        )
        .left_join(actor::table.on(tent_record::created_by.eq(actor::did)))
        .left_join(profile::table.on(tent_record::created_by.eq(profile::actor)))
        .left_join(
            campsite_member::table.on(tent_record::created_by
                .eq(campsite_member::actor)
                .and(tent_record::campsite.eq(campsite_member::campsite))),
        )
        .load::<(
            TentRecord,
            Option<Actor>,
            Option<Profile>,
            Option<CampsiteMember>,
        )>(&mut conn)
        .map_err(handle_all_db_errors)?;

    let records = records
        .iter()
        .map(|x| record_view_basic(&x.0, x.1.as_ref(), x.2.as_ref(), x.3.as_ref()))
        .collect::<Vec<_>>();

    return Ok(Json(records));
}
