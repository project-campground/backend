use crate::chat::campground::permission::PermissionViewEmbedded;

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TentViewEmbedded {
    pub key: String,

    pub name: String,
    pub description: String,
    pub r#type: String,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TentViewInList {
    pub key: String,
    pub parent: Option<String>,

    pub name: String,
    pub description: String,
    pub r#type: String,

    pub position: i32,

    pub permissions: Vec<PermissionViewEmbedded>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TentViewBasic {
    pub key: String,
    pub campsite_id: String,
    pub bonfire_id: String,
    pub parent: Option<String>,

    pub name: String,
    pub description: String,
    pub r#type: String,

    pub position: i32,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TentViewDetailed {
    pub key: String,
    pub campsite_id: String,
    pub bonfire_id: String,
    pub parent: Option<String>,

    pub name: String,
    pub description: String,
    pub r#type: String,

    pub position: i32,

    pub created_by: String,
    pub created_at: String,
    pub updated_by: String,
    pub updated_at: String,
}
