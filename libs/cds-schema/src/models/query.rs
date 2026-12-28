use uuid::Uuid;

#[derive(
    Queryable, Identifiable, Selectable, Clone, Debug, PartialEq, Default, Serialize, Deserialize,
)]
#[diesel(primary_key(id))]
#[diesel(table_name = crate::schema::cds::role)]
#[diesel(check_for_backend(diesel::pg::Pg))]
#[serde(rename_all = "camelCase")]
pub struct PermissionedRole {
    #[diesel(column_name = id)]
    pub id: Uuid,

    #[diesel(column_name = priority)]
    pub priority: i32,

    #[diesel(column_name = permissions)]
    pub permissions: i32,
}
