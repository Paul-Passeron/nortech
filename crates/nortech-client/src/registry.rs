use bevy::prelude::*;
use nortech_core::registry::{
    blocks::BlockRegistry, items::ItemRegistry, tiers::TierRegistry,
};

pub struct RegistryPlugin;

#[derive(Deref, DerefMut, Resource)]
pub struct BlockRegistryRes(pub BlockRegistry);

#[derive(Deref, DerefMut, Resource)]
pub struct ItemRegistryRes(pub ItemRegistry);

#[derive(Deref, DerefMut, Resource)]
pub struct TierRegistryRes(pub TierRegistry);

impl Plugin for RegistryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BlockRegistryRes(BlockRegistry::new()))
            .insert_resource(ItemRegistryRes(ItemRegistry::new()))
            .insert_resource(TierRegistryRes(TierRegistry::new()));
    }
}
