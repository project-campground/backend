use campground_lexicon::chat::campground::member::MemberViewBasic;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Profile},
    schema::cds::{actor, campsite_member, profile},
};
use diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, QueryDsl, RunQueryDsl};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    types::{
        campsite::{CampsiteItemListQuery, HasCampsiteReference},
        member::MemberListReferenceQuery,
    },
    views::members::member_view_basic,
    xrpc::{auth::Authorization, error::Result},
};

#[get("/xrpc/chat.campground.member.getMembers?<query..>", rank = 1)]
pub async fn get_members_any<'a>(
    auth: Authorization<'a>,
    query: CampsiteItemListQuery<'a>,
) -> Result<Json<Vec<MemberViewBasic>>> {
    let CampsiteItemListQuery {
        limit,
        offset,
        campsite_id: _,
    } = query;

    let (campsite, _) = query.campsite_membership(&auth)?;

    let mut conn = establish_connection().unwrap();

    let members = campsite_member::table
        .filter(campsite_member::campsite.eq(&campsite.id))
        .limit(limit)
        .offset(offset)
        .inner_join(actor::table.on(actor::did.eq(campsite_member::actor)))
        .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
        .load::<(CampsiteMember, Actor, Option<Profile>)>(&mut conn)?
        .iter()
        .map(|a| member_view_basic(&a.0, a.2.as_ref(), &a.1))
        .collect::<Vec<MemberViewBasic>>();

    return Ok(Json(members));
}

#[get("/xrpc/chat.campground.campsite.getMembers?<query..>", rank = 2)]
pub async fn get_members_given<'a>(
    auth: Authorization<'a>,
    query: MemberListReferenceQuery<'a>,
) -> Result<Json<Vec<MemberViewBasic>>> {
    let mut conn = establish_connection().unwrap();

    let (campsite, _) = query.campsite_membership(&auth)?;

    let members = campsite_member::table
        .filter(
            campsite_member::campsite
                .eq(&campsite.id)
                .and(campsite_member::actor.eq_any(&query.actors)),
        )
        .inner_join(actor::table.on(actor::did.eq(campsite_member::actor)))
        .left_join(profile::table.on(profile::actor.eq(campsite_member::actor)))
        .load::<(CampsiteMember, Actor, Option<Profile>)>(&mut conn)?
        .iter()
        .map(|(member, actor, profile)| member_view_basic(&member, profile.as_ref(), &actor))
        .collect::<Vec<MemberViewBasic>>();

    return Ok(Json(members));
}
