use campground_lexicon::chat::campground::records::{RecordViewBasic, RecordViewDetailed};
use cds_schema::models::cds::{Actor, CampsiteMember, Profile, Tent, TentRecord};

use crate::{
    helpers::tent::{DatabaseType, RecordCollection},
    views::{members::created_by_view, tents::tent_view_embedded, util::serialize_datetime},
};

pub fn record_view_basic(
    record: &TentRecord,
    actor: Option<&Actor>,
    profile: Option<&Profile>,
    member: Option<&CampsiteMember>,
) -> RecordViewBasic {
    return RecordViewBasic {
        key: record.key.clone(),
        collection: RecordCollection::from_database(&record.collection).to_string(),
        created_at: serialize_datetime(record.created_at),
        created_by: created_by_view(&record.created_by, actor, profile, member),
        updated_at: record.updated_at.map(|value| serialize_datetime(value)),
        value: record.value.clone(),
    };
}

pub fn record_view_detailed(
    tent: &Tent,
    record: &TentRecord,
    actor: Option<&Actor>,
    profile: Option<&Profile>,
    member: Option<&CampsiteMember>,
) -> RecordViewDetailed {
    return RecordViewDetailed {
        campsite_id: tent.campsite.clone(),
        bonfire_id: tent.bonfire.clone(),
        tent: tent_view_embedded(tent),

        key: record.key.clone(),
        collection: RecordCollection::from_database(&record.collection).to_string(),

        created_at: serialize_datetime(record.created_at),
        created_by: created_by_view(&record.created_by, actor, profile, member),
        updated_at: record.updated_at.map(|value| serialize_datetime(value)),

        value: record.value.clone(),
    };
}
