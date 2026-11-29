use bevy::prelude::*;
use nortech_core::{
    BlockId,
    protocol::{BreakBlockMsg, PlaceBlockMsg},
};

use super::targetted_block::TargetedBlockPlugin;
use crate::{
    logging::Logger, net::ClientConnectionRes,
    player::targetted_block::TargetedBlock, registry::BlockRegistryRes,
    world::WorldRes,
};

pub struct PlaceBreakBlocksPlugin;

impl PlaceBreakBlocksPlugin {
    fn break_and_place_blocks(
        buttons: Res<ButtonInput<MouseButton>>,
        targeted_block: Res<TargetedBlock>,
        connection: ResMut<ClientConnectionRes>,
        world: ResMut<WorldRes>,
        logger: Res<Logger>,
        registry: Res<BlockRegistryRes>,
    ) {
        let Some(info) = targeted_block.0 else { return };
        if buttons.just_pressed(MouseButton::Left) {
            break_block(connection, world, logger, info);
        } else if buttons.just_pressed(MouseButton::Right) {
            place_block(connection, world, registry, logger, info);
        }
    }
}

fn break_block(
    mut connection: ResMut<ClientConnectionRes>,
    mut world: ResMut<WorldRes>,
    logger: Res<Logger>,
    info: nortech_core::raycast::RaycastHitInfo,
) {
    // Client-side prediction: Break the block, and update later if the
    // server isn't okay with it
    world.world.set_block(info.block, BlockId::AIR);
    world.chunks_to_mesh.push(info.block.chunk());

    let _ = connection.send(BreakBlockMsg { pos: info.block }, logger);
}

fn place_block(
    mut connection: ResMut<ClientConnectionRes>,
    mut world: ResMut<WorldRes>,
    registry: Res<BlockRegistryRes>,
    logger: Res<Logger>,
    info: nortech_core::raycast::RaycastHitInfo,
) {
    let pos_of_block_to_place = info.block.facing(info.face);
    let stone = registry.registry().get_id("plank").unwrap();

    let msg = PlaceBlockMsg { pos: pos_of_block_to_place, block: stone };

    // Client-side prediction: Place the block, and update later
    // if the server isn't okay with it
    world.world.set_block(msg.pos, msg.block);
    world.chunks_to_mesh.push(info.block.chunk());

    let _ = connection.send(msg, logger);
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
