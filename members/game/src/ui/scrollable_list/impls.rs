use std::cell::Ref;

use crate::prelude::*;

pub fn fetch_env_id<'a>(
    data_ref: &'a Ref<'_, GameData>,
) -> &'a DataIndex<EnvKey, EnvironmentPreset> {
    &data_ref.environment
}

pub fn fetch_entity_id<'a>(
    data_ref: &'a Ref<'_, GameData>,
) -> &'a DataIndex<EntPKey, EntityPreset> {
    &data_ref.entities
}

pub fn fetch_item_id<'a>(data_ref: &'a Ref<'_, GameData>) -> &'a DataIndex<ItemKey, Item> {
    &data_ref.items
}
