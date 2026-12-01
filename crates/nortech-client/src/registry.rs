use bevy::prelude::*;
use nortech_core::registry::blocks::BlockRegistry;

pub struct RegistryPlugin;

#[derive(Deref, DerefMut, Resource)]
pub struct BlockRegistryRes(pub BlockRegistry);

impl Plugin for RegistryPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BlockRegistryRes(BlockRegistry::new()));
    }
}
