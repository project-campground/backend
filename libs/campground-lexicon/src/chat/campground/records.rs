use serde_json::Value;

use crate::chat::campground::{member::MemberViewAuthor, tent::TentViewEmbedded};

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordViewBasic {
    pub key: String,
    pub collection: String,

    pub created_at: String,
    pub created_by: MemberViewAuthor,
    pub updated_at: Option<String>,

    pub value: Value,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordViewDetailed {
    pub campsite_id: String,
    pub bonfire_id: String,
    pub tent: TentViewEmbedded,

    pub key: String,
    pub collection: String,

    pub created_at: String,
    pub created_by: MemberViewAuthor,
    pub updated_at: Option<String>,

    pub value: Value,
}
