use campground_lexicon::chat::campground::tent::{
    TentViewBasic, TentViewDetailed, TentViewEmbedded,
};
use cds_schema::models::cds::Tent;

use crate::{
    helpers::tent::{DatabaseType, TentType},
    views::util::serialize_datetime,
};

pub fn tent_view_embedded(tent: &Tent) -> TentViewEmbedded {
    return TentViewEmbedded {
        key: tent.key.clone(),
        name: tent.name.clone(),
        description: tent.description.clone(),
        r#type: TentType::from_database(&tent.r#type).to_string(),
    };
}

pub fn tent_view_basic(tent: &Tent) -> TentViewBasic {
    return TentViewBasic {
        key: tent.key.clone(),
        campsite_id: tent.campsite.clone(),
        bonfire_id: tent.bonfire.clone(),
        parent: tent.parent.clone(),
        name: tent.name.clone(),
        description: tent.description.clone(),
        r#type: TentType::from_database(&tent.r#type).to_string(),
        position: tent.priority,
    };
}

pub fn tent_view_detailed(tent: &Tent) -> TentViewDetailed {
    return TentViewDetailed {
        key: tent.key.clone(),
        campsite_id: tent.campsite.clone(),
        bonfire_id: tent.bonfire.clone(),
        parent: tent.parent.clone(),
        name: tent.name.clone(),
        description: tent.description.clone(),
        r#type: TentType::from_database(&tent.r#type).to_string(),
        position: tent.priority,
        created_by: tent.created_by.clone(),
        created_at: serialize_datetime(tent.created_at),
        updated_by: tent.updated_by.clone(),
        updated_at: serialize_datetime(tent.updated_at),
    };
}
