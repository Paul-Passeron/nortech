use bevy::prelude::*;
use nortech_core::{
    BlockId,
    protocol::{BreakBlockMsg, PlaceBlockMsg},
};

use super::targetted_block::TargetedBlockPlugin;
use crate::{
    logging::Logger,
    net::ClientConnectionRes,
    player::{
        Player,
        inventory::{InventoryComponent, PlayerInventoryState},
        targetted_block::TargetedBlock,
    },
    registry::{BlockRegistryRes, ItemRegistryRes},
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
        br: Res<BlockRegistryRes>,
        ir: Res<ItemRegistryRes>,

        mut player: Single<
            (&mut InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
    ) {
        let Some(info) = targeted_block.0 else { return };
        let (pos, block) = if buttons.just_pressed(MouseButton::Left) {
            (info.block, BlockId::AIR)
        } else if buttons.just_pressed(MouseButton::Right) {
            let slot = player.1.selected_slot();
            let Some(stack_in_hand) = player.0.get(slot) else {
                return;
            };

            let Some(block) = &ir.def(stack_in_hand.id()).block else {
                return;
            };

            let Some(block_id) = br.registry().get_id(block) else {
                return;
            };
            match player.0.extract(slot, 1) {
                Ok(extracted) => {
                    if extracted.removed.is_none() {
                        logger.error("Could not remove block to place");
                        return;
                    }
                }
                Err(err) => {
                    logger.error(format!(
                        "Could not remove block to place: {err:?}"
                    ));
                    return;
                }
            }
            (info.block.facing(info.face), block_id)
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
