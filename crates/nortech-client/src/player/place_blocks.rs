use bevy::prelude::*;
use nortech_core::{
    BlockId,
    protocol::{BreakBlockMsg, PlaceBlockMsg},
};

use super::targetted_block::TargetedBlockPlugin;
use crate::{
    logging::Logger,
    net::ClientConnectionRes,
    player::targetted_block::TargetedBlock,
    registry::BlockRegistryRes,
    world::{WorldRes, prediction::PendingEdits},
};

pub struct PlaceBreakBlocksPlugin;

impl PlaceBreakBlocksPlugin {
    fn break_and_place_blocks(
        buttons: Res<ButtonInput<MouseButton>>,
        targeted_block: Res<TargetedBlock>,
        mut connection: ResMut<ClientConnectionRes>,
        mut world: ResMut<WorldRes>,
        mut edits: ResMut<PendingEdits>,
        logger: Res<Logger>,
        registry: Res<BlockRegistryRes>,
    ) {
        let Some(info) = targeted_block.0 else { return };
        let (pos, block) = if buttons.just_pressed(MouseButton::Left) {
            (info.block, BlockId::AIR)
        } else if buttons.just_pressed(MouseButton::Right) {
            // Always plank until the hotbar exists.
            let plank = registry.registry().get_id("plank").unwrap();
            (info.block.facing(info.face), plank)
        } else {
            return;
        };

        // Client-side prediction: apply the edit now, the server's
        // `EditResult` confirms or corrects it (see `PendingEdits`).
        let id = edits.predict(&mut world.world, pos, block);
        world.chunks_to_mesh.push(pos.chunk());

        let _ = if block == BlockId::AIR {
            connection.send(BreakBlockMsg { id, pos }, logger)
        } else {
            connection.send(PlaceBlockMsg { id, pos, block }, logger)
        };
    }
}

impl Plugin for PlaceBreakBlocksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            Self::break_and_place_blocks
                .after(TargetedBlockPlugin::update_targeted_block),
        );
    }
}
