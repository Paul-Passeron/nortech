use bevy::prelude::*;
use nortech_core::registry::BlockRegistry;

pub struct RegistryPlugin;

#[derive(Deref, Resource)]
pub struct BlockRegistryRes(BlockRegistry);

impl Plugin for RegistryPlugin {
    fn build(&self, app: &mut App) {
        // This should be sent by the server, so maybe have it empty at the
        // start
        app.insert_resource(BlockRegistryRes(BlockRegistry::default()));
    }
}
