use campground_lexicon::chat::campground::tent::TentViewInList;
use cds_schema::{
    models::cds::{Permission, Tent},
    schema::cds::{permission, role, tent},
};
use diesel::{
    BoolExpressionMethods, ExpressionMethods, IntoSql, QueryDsl, RunQueryDsl, dsl::not,
    sql_types::Bool,
};
use multimap::MultiMap;
use rocket::serde::json::Json;
use uuid::Uuid;

use crate::{
    database::{DbConnection, establish_connection},
    get_allowed_or_inherited,
    helpers::{
        api::{handle_all_db_errors, handle_select_first_error},
        filtered::get_allowed_and_denied_item_ids,
        permissions::{PermissionFlag, state::PermissionState},
        tent::{DatabaseType, TentType},
    },
    types::{
        bonfire::{BonfireReferenceQuery, HasBonfireReference},
        campsite::HasCampsiteReference,
    },
    util::iter::AggregatePermissions,
    views::permissions::permission_view_embedded,
    xrpc::{
        auth::Authorization,
        error::{Result, XRPCError},
    },
};

#[get("/xrpc/chat.campground.tent.getTents?<query..>")]
pub async fn get_tents<'a>(
    auth: Authorization<'a>,
    query: BonfireReferenceQuery<'a>,
) -> Result<Json<Vec<TentViewInList>>> {
    let (campsite, member) = query.campsite_membership(&auth)?;

    if campsite.owner == auth.actor_did {
        return unchecked::get_tents(&campsite.id, query.bonfire_id).await;
    }

    let mut conn = establish_connection().unwrap();

    let member_roles = &member
        .roles
        .iter()
        .filter_map(|&x| x)
        .collect::<Vec<Uuid>>();

    let member_has_role_perms = member_has_role_permissions(&mut conn, member_roles)?;

    let permissions = permission::table
        .filter(
            permission::bonfire.eq(query.bonfire_id).and(
                permission::role
                    .eq_any(member_roles)
                    .or(permission::actor.eq(&auth.actor_did)),
            ),
        )
        .load::<Permission>(&mut conn)
        .map_err(handle_all_db_errors)?;

    let bonfire = query.bonfire()?;
    let can_view_bonfire = has_perms_to_view_bonfire(member_has_role_perms, &permissions.iter())?;

    if !(bonfire.home || can_view_bonfire) {
        return Err(XRPCError::Forbidden(
            "No given permission to do that".to_string(),
        ));
    }

    // To reduce allocations, but it also increases memory that will not be needed to be allocated
    // Divided by three, so the memory is significantly reduced and only a few reallocations would be needed
    let expected_capacity = permissions.len() / 3;

    let mut tent_permissions = MultiMap::with_capacity(expected_capacity);

    // To not filter like a dozen times
    for permission in permissions.clone() {
        if let Some(tent) = permission.tent.clone() {
            tent_permissions.insert(tent, permission);
        }
    }

    let tent_states = &get_allowed_and_denied_item_ids(
        &mut permissions
            .iter()
            .filter(|item| item.tent.is_some())
            .map(|perm| (perm.tent.clone().unwrap(), perm.permissions as u64)),
    );
    let allowed_tents = tent_states
        .get_vec(&true)
        .cloned()
        .unwrap_or_else(|| vec![]);
    let denied_tents = tent_states
        .get_vec(&false)
        .cloned()
        .unwrap_or_else(|| vec![]);

    let tents = tent::table
        .filter(
            // Scoping
            tent::campsite
                .eq(&bonfire.campsite)
                .and(tent::bonfire.eq(&bonfire.id))
                .and(get_allowed_or_inherited!(
                    id: tent::key,
                    allowed: &allowed_tents,
                    denied: &denied_tents,
                    inherit: can_view_bonfire
                )),
        )
        .load::<Tent>(&mut conn)
        .map_err(handle_all_db_errors)?
        .iter()
        .map(|tent| TentViewInList {
            key: tent.key.clone(),
            name: tent.name.clone(),
            parent: tent.parent.clone(),
            r#type: TentType::from_database(&tent.r#type).to_string(),
            description: tent.description.to_owned(),
            position: tent.priority,
            permissions: tent_permissions.get_vec(&tent.key).map_or_else(
                || vec![],
                |tent_permissions| {
                    tent_permissions
                        .iter()
                        .map(permission_view_embedded)
                        .collect::<Vec<_>>()
                },
            ),
        })
        .collect::<Vec<_>>();

    return Ok(Json(tents));
}

fn member_has_role_permissions(
    conn: &mut DbConnection,
    member_roles: &Vec<Uuid>,
) -> Result<bool, XRPCError> {
    let role_permissions = &role::table
        .filter(role::id.eq_any(member_roles))
        .select(role::permissions)
        .load::<i32>(conn)
        .map_err(handle_select_first_error)?;

    let member_role_permissions = role_permissions
        .iter()
        .fold(0u32, |initial, &role_permission| {
            initial | (role_permission as u32)
        });

    Ok(member_role_permissions & PermissionFlag::VIEW_TENT == PermissionFlag::VIEW_TENT)
}

fn has_perms_to_view_bonfire<'a, T>(has_role_perm: bool, all_perms: &T) -> Result<bool>
where
    T: Iterator<Item = &'a Permission>,
    T: Clone,
{
    let bonfire_perms = all_perms.clone().filter(|x| x.tent.is_none());
    let perms = bonfire_perms.aggregate_permissions();

    Ok(
        PermissionState::from_single(&perms, PermissionFlag::VIEW_TENT)
            .with_condition(has_role_perm),
    )
}
mod unchecked;
