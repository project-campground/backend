use cds_schema::{
    models::cds::{Bonfire, Campsite, CampsiteMember},
    schema::cds,
};
use diesel::{BoolExpressionMethods, ExpressionMethods, QueryDsl, RunQueryDsl};
use uuid::Uuid;

use crate::{
    database::DbConnection,
    expect_permission,
    helpers::{
        api::{handle_all_db_errors, handle_select_first_error},
        permissions::{
            PermissionFlag,
            check::{PermissionCheck, PermissionCheckTestable, scoped_permission},
        },
    },
    xrpc::error::XRPCError,
};

pub fn check_bonfire_existence(
    conn: &mut DbConnection,
    campsite: &Campsite,
    member: &CampsiteMember,
    moved_bonfire_id: &str,
) -> Result<(), XRPCError> {
    let bonfires = &cds::bonfire::table
        .filter(
            cds::bonfire::id
                .eq(moved_bonfire_id)
                .and(cds::bonfire::campsite.eq(&campsite.id)),
        )
        .load::<Bonfire>(conn)
        .map_err(handle_select_first_error)?;

    if bonfires.len() == 0 {
        return Err(XRPCError::BadRequest(
            "Bonfire supplied in 'bonfire_id' does not exist".to_string(),
        ));
    }

    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &campsite.id,
                &moved_bonfire_id,
                None
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    return Ok(());
}

pub fn check_parent_existence(
    conn: &mut DbConnection,
    campsite: &Campsite,
    member: &CampsiteMember,
    parent_id: Uuid,
) -> Result<String, XRPCError> {
    let tent_categories = &cds::tent::table
        .filter(cds::tent::id.eq(parent_id))
        .select((cds::tent::campsite, cds::tent::bonfire))
        .load::<(String, String)>(conn)
        .map_err(handle_select_first_error)?;

    if tent_categories.len() == 0 {
        return Err(XRPCError::NotFound);
    }

    let tent_category = tent_categories.first().unwrap();

    // Can't move tent out of campsite
    if tent_category.0 != campsite.id {
        return Err(XRPCError::NotFound);
    }

    // FIXME: Reduce duplicate fetching for bonfire permissions
    expect_permission!(
        PermissionCheck::member(&member)
            .is_owner(&campsite)
            .skip_if_owner(|permission| scoped_permission(
                permission.fetch_roles(),
                &campsite.id,
                &tent_category.1,
                Some(&parent_id)
            )
            .has_permissions(PermissionFlag::VIEW_TENT | PermissionFlag::MANAGE_TENTS))?
    );

    return Ok(tent_category.1.clone());
}
pub fn can_hoist_tent(
    conn: &mut DbConnection,
    campsite: &str,
    bonfire: &str,
) -> Result<bool, diesel::result::Error> {
    let count = cds::tent::table
        .filter(
            cds::tent::campsite
                .eq(campsite)
                .and(cds::tent::bonfire.eq(bonfire))
                .and(cds::tent::hoist.eq(true)),
        )
        .count()
        .first::<i64>(conn)?;

    return Ok(count < 200);
}
pub fn ensure_can_hoist(
    conn: &mut DbConnection,
    campsite: &str,
    bonfire: &str,
) -> Result<(), XRPCError> {
    let can_hoist = can_hoist_tent(conn, campsite, bonfire).map_err(handle_all_db_errors)?;

    if !can_hoist {
        return Err(XRPCError::Forbidden(
            "Cannot hoist more than 200 tents".to_string(),
        ));
    }

    Ok(())
}

#[macro_export]
macro_rules! make_room_for_items {
    ($table: path, $id_column: path, $priority_column: path, $filter: expr; $conn: expr, $position: expr) => {
        let items_exist_in_pos = $table
            .filter(
                $filter
                    .and($priority_column.eq($position)),
            )
            .count()
            .first::<i64>($conn)?;

        // No other items to update
        if items_exist_in_pos < 1 {
            return Ok(vec![]);
        }

        // Make other tents go below it (since client is expected to add 1 when putting below a tent already)
        return diesel::update($table)
            .filter(
                $filter
                    // Update only item at that position and below
                    .and($priority_column.ge($position))
                    // Make sure it can even go down
                    .and(
                        $priority_column
                            .cast::<BigInt>()
                            .add(1)
                            .le(i32::MAX as i64),
                    ),
            )
            .set(($priority_column.eq($priority_column + 1)))
            .returning(($id_column, $priority_column))
            .load::<(Uuid, i32)>($conn);
    };
}
