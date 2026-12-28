use campground_lexicon::chat::campground::permission::PermissionViewDetailed;
use cds_schema::{
    models::cds::{Actor, CampsiteMember, Permission, Profile, Role},
    schema::cds::{actor, campsite_member, permission, profile, role, tent},
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, JoinOnDsl, NullableExpressionMethods,
    PgExpressionMethods, QueryDsl, RunQueryDsl, sql_types::Bool,
};
use rocket::serde::json::Json;

use crate::{
    database::establish_connection,
    expect_permission,
    helpers::permissions::{
        PermissionFlag,
        check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
    },
    types::campsite::HasCampsiteReference,
    views::permissions::permission_view_detailed,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[derive(FromForm)]
pub struct GetPermissionsQuery<'a> {
    #[field(name = "tent", validate = len(3..=32).or_else(msg!("Tent keys can only be strings length of 3 to 48 symbols")))]
    pub tent_key: Option<&'a str>,
    #[field(name = "campsite")]
    pub campsite_id: &'a str,
    #[field(name = "bonfire")]
    pub bonfire_id: Option<&'a str>,
    #[field(name = "nonSelf", default = false)]
    pub non_self: bool,
}
impl<'a> HasCampsiteReference<'a> for GetPermissionsQuery<'a> {
    fn campsite_id(&self) -> &'a str {
        self.campsite_id
    }
}

macro_rules! get_scoped_permissions {
    (campsite: $campsite: expr, bonfire: $bonfire: expr, tent: $tent: expr, member: $member: expr, non_self: $non_self: expr) => {{
        // Since it depends from where you want to get permissions
        expect_permission!(
            PermissionCheck::member(&$member)
                .is_owner(&$campsite)
                .skip_if_owner(|permission| scoped_permission(
                    permission.fetch_roles(),
                    &$campsite.id,
                    $bonfire,
                    $tent
                )
                .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
        );
        let mut conn = establish_connection().unwrap();

        let permissions = permission::table
            .filter(
                permission::campsite
                    .eq(&$campsite.id)
                    .and(permission::bonfire.eq($bonfire))
                    .and(permission::tent.is_not_distinct_from($tent))
                    .and(
                        permission::role
                            .is_null()
                            .and(permission::actor.ne(&$member.actor))
                            .or::<bool, Bool>(!$non_self),
                    ),
            )
            // Generally for more details
            .left_join(
                role::table.on(permission::role
                    .is_not_null()
                    .and(role::id.eq(permission::role.assume_not_null()))),
            )
            // All 3 tables for members
            .left_join(
                campsite_member::table.on(permission::actor
                    .is_not_null()
                    .and(campsite_member::actor.eq(permission::actor.assume_not_null()))),
            )
            .left_join(
                profile::table.on(permission::actor.is_not_null().and(
                    profile::actor
                        .eq(permission::actor.assume_not_null())
                        .assume_not_null(),
                )),
            )
            .left_join(
                actor::table.on(permission::actor
                    .is_not_null()
                    .and(actor::did.eq(permission::actor.assume_not_null()))),
            )
            .load::<(
                Permission,
                Option<Role>,
                Option<CampsiteMember>,
                Option<Profile>,
                Option<Actor>,
            )>(&mut conn)?
            .iter()
            .map(|(permission, role, member, profile, actor)| {
                permission_view_detailed(
                    permission,
                    role.as_ref(),
                    actor
                        .as_ref()
                        .map(|actor| (actor, profile.as_ref(), member.as_ref())),
                )
            })
            .collect::<Vec<PermissionViewDetailed>>();

        Ok(Json(permissions))
    }};
}

#[get("/xrpc/chat.campground.permission.getPermissions?<query..>", rank = 1)]
pub async fn get_permissions<'a>(
    auth: Authorization<'a>,
    query: GetPermissionsQuery<'a>,
) -> Result<Json<Vec<PermissionViewDetailed>>> {
    let non_self = query.non_self;

    let (campsite, member) = query.campsite_membership(&auth)?;

    match (query.tent_key, query.bonfire_id) {
        (None, None) => {
            return Err(XRPCError::BadRequest(
                "Expected either 'tent' or 'bonfire' query parameters".to_string(),
            ));
        }
        (Some(_), Some(_)) => {
            return Err(XRPCError::BadRequest(
                "Expected either 'tent' or 'bonfire' query parameters".to_string(),
            ));
        }
        (Some(tent_key), None) => {
            let mut conn = establish_connection().unwrap();

            let tent_bonfire = tent::table
                .filter(tent::campsite.eq(&campsite.id).and(tent::key.eq(tent_key)))
                .select(tent::bonfire)
                .first::<String>(&mut conn)?;

            get_scoped_permissions!(
                campsite: campsite,
                bonfire: &tent_bonfire,
                tent: Some(&tent_key),
                member: member,
                non_self: non_self
            )
        }
        (None, Some(bonfire_id)) => {
            get_scoped_permissions!(
                campsite: campsite,
                bonfire: bonfire_id,
                tent: Option::<&str>::None,
                member: member,
                non_self: non_self
            )
        }
    }
}
