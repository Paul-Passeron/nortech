use bevy::prelude::*;
use nortech_core::{
    BlockId, BlockPos,
    inventory::Inventory,
    player::player_aabb_from_eye_position,
    protocol::{BreakBlockMsg, PlaceBlockMsg, UseBlockMsg},
    raycast::RaycastHitInfo,
    registry::blocks::BlockRegistry,
};

use super::targetted_block::TargetedBlockPlugin;
use crate::{
    logging::Logger,
    net::ClientConnectionRes,
    player::{
        Player,
        inventory::{InventoryComponent, PlayerInventoryState},
        movement::PhysicalTranslation,
        targetted_block::TargetedBlock,
    },
    registry::{BlockRegistryRes, ItemRegistryRes},
    sets::ClientSet,
    world::{WorldRes, prediction::edits::PendingEdits},
};

pub struct PlaceBreakBlocksPlugin;

type PlayerInteractionQuery<'w, 's, 'a> = Single<
    'w,
    's,
    (
        &'a mut InventoryComponent,
        &'a PlayerInventoryState,
        &'a PhysicalTranslation,
    ),
    With<Player>,
>;

impl PlaceBreakBlocksPlugin {
    // TODO: Have less arguments to this function
    #[allow(clippy::too_many_arguments)]
    fn break_and_place_blocks(
        mbs: Res<ButtonInput<MouseButton>>,
        kbs: Res<ButtonInput<KeyCode>>,
        targeted_block: Res<TargetedBlock>,
        connection: ResMut<ClientConnectionRes>,
        world: ResMut<WorldRes>,
        edits: ResMut<PendingEdits>,
        logger: Res<Logger>,
        br: Res<BlockRegistryRes>,
        ir: Res<ItemRegistryRes>,
        player: PlayerInteractionQuery,
    ) {
        let Some(info) = targeted_block.0 else { return };
        // `slot` is `Some` for placements: the server places the block of
        // that slot's item.
        if mbs.just_pressed(MouseButton::Left) {
            send_break_block_msg(
                connection,
                world,
                edits,
                logger,
                info.block,
                BlockId::AIR,
                None,
            );
        } else if mbs.just_pressed(MouseButton::Right) {
            use_or_place_block(
                kbs, connection, world, edits, logger, br, ir, player, info,
            );
        }
    }
}

fn interact(
    kbs: Res<ButtonInput<KeyCode>>,
    world: &WorldRes,
    br: &BlockRegistry,
    pos: BlockPos,
) -> bool {
    let target = world.world.get_block_or_air(pos);
    !kbs.pressed(KeyCode::ShiftLeft)
        && br.get_from_id(target).and_then(|def| def.entity).is_some()
}

#[allow(clippy::too_many_arguments)]
fn use_or_place_block(
    kbs: Res<ButtonInput<KeyCode>>,
    mut connection: ResMut<ClientConnectionRes>,
    world: ResMut<WorldRes>,
    edits: ResMut<PendingEdits>,
    logger: Res<Logger>,
    br: Res<BlockRegistryRes>,
    ir: Res<ItemRegistryRes>,
    player: PlayerInteractionQuery,
    info: RaycastHitInfo,
) {
    if interact(kbs, &world, &br, info.block) {
        use_block(&mut connection, &logger, info);
    } else {
        place_block(connection, world, edits, logger, ir, player, info);
    }
}

fn place_block(
    connection: ResMut<ClientConnectionRes>,
    world: ResMut<WorldRes>,
    edits: ResMut<PendingEdits>,
    logger: Res<Logger>,
    ir: Res<ItemRegistryRes>,
    player: PlayerInteractionQuery,
    info: RaycastHitInfo,
) {
    let mut player = player.into_inner();
    let slot = player.1.selected_slot();

    let target = info.block.facing(info.face);
    let target_aabb = target.aabb_for_placing();
    let bb = player_aabb_from_eye_position(player.2.0);
    if bb.intersects(&target_aabb) {
        return;
    }
    let Some(block_id) =
        try_place_block(&ir, player.0.as_mut(), player.1, &logger)
    else {
        return;
    };
    send_break_block_msg(
        connection,
        world,
        edits,
        logger,
        target,
        block_id,
        Some(slot),
    );
}

fn use_block(
    connection: &mut ResMut<'_, ClientConnectionRes>,
    logger: &Logger,
    info: RaycastHitInfo,
) {
    if let Err(err) = connection.send(UseBlockMsg { pos: info.block }, logger) {
        logger.error(format!("Error sending use block msg: {err:?}"));
    }
}

fn send_break_block_msg(
    mut connection: ResMut<ClientConnectionRes>,
    mut world: ResMut<WorldRes>,
    mut edits: ResMut<PendingEdits>,
    logger: Res<Logger>,
    pos: BlockPos,
    block: BlockId,
    slot: Option<usize>,
) {
    // Client-side prediction: apply the edit now, the server's
    // `EditResult` confirms or corrects it (see `PendingEdits`).
    let id = edits.predict(&mut world.world, pos, block);
    world.chunks_to_mesh.push(pos.chunk());

    let _ = match slot {
        None => connection.send(BreakBlockMsg { id, pos }, &logger),
        Some(slot) => connection.send(PlaceBlockMsg { id, pos, slot }, &logger),
    };
}

fn try_place_block(
    ir: &ItemRegistryRes,
    inventory: &mut Inventory,
    state: &PlayerInventoryState,
    logger: &Logger,
) -> Option<BlockId> {
    let slot = state.selected_slot();
    let stack_in_hand = inventory.get(slot)?;
    let block_id = ir.def(stack_in_hand.id()).block?;
    match inventory.extract(slot, 1) {
        Ok(extracted) => {
            if extracted.removed.is_none() {
                logger.error("Could not remove block to place");
                return None;
            }
        }
        Err(err) => {
            logger.error(format!("Could not remove block to place: {err:?}"));
            return None;
        }
    }
    Some(block_id)
}

impl Plugin for PlaceBreakBlocksPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            Self::break_and_place_blocks
                .in_set(ClientSet::GameplayInput)
                .after(TargetedBlockPlugin::update_targeted_block),
        );
    }
}
