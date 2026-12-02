use bevy::prelude::*;
use nortech_core::{
    BlockId,
    items::{InsertResponse, Inventory, ItemMetadata, ItemStack, ItemType},
    protocol::{BreakBlockMsg, PlaceBlockMsg},
    raycast::RaycastHitInfo,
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
    sets::ClientSet,
    world::{WorldRes, prediction::PendingEdits},
};

pub struct PlaceBreakBlocksPlugin;

impl PlaceBreakBlocksPlugin {
    // TODO: Have less arguments to this function
    fn break_and_place_blocks(
        mbs: Res<ButtonInput<MouseButton>>,
        kbs: Res<ButtonInput<KeyCode>>,
        targeted_block: Res<TargetedBlock>,
        mut connection: ResMut<ClientConnectionRes>,
        mut world: ResMut<WorldRes>,
        mut edits: ResMut<PendingEdits>,
        logger: Res<Logger>,
        br: Res<BlockRegistryRes>,
        ir: Res<ItemRegistryRes>,
        player: Single<
            (&mut InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
    ) {
        let Some(info) = targeted_block.0 else { return };
        // `slot` is `Some` for placements: the server places the block of
        // that slot's item.
        let (pos, block, slot) = if mbs.just_pressed(MouseButton::Left) {
            (info.block, BlockId::AIR, None)
        } else if mbs.just_pressed(MouseButton::Right) {
            let mut player = player.into_inner();
            let Some(block_id) =
                try_place_block(&br, &ir, player.0.as_mut(), player.1, &logger)
            else {
                return;
            };
            (
                info.block.facing(info.face),
                block_id,
                Some(player.1.selected_slot()),
            )
        } else if kbs.just_pressed(KeyCode::KeyN) {
            let mut player = player.into_inner();
            let _ = try_to_insert_block_in_inventory(
                &world,
                &br,
                &ir,
                player.0.as_mut(),
                player.1,
                info,
            );
            return;
        } else {
            return;
        };

        // Client-side prediction: apply the edit now, the server's
        // `EditResult` confirms or corrects it (see `PendingEdits`).
        let id = edits.predict(&mut world.world, pos, block);
        world.chunks_to_mesh.push(pos.chunk());

        let _ = match slot {
            None => connection.send(BreakBlockMsg { id, pos }, logger),
            Some(slot) => {
                connection.send(PlaceBlockMsg { id, pos, slot }, logger)
            }
        };
    }
}

fn try_to_insert_block_in_inventory(
    world: &ResMut<'_, WorldRes>,
    br: &BlockRegistryRes,
    ir: &ItemRegistryRes,
    inventory: &mut Inventory,
    state: &PlayerInventoryState,
    info: RaycastHitInfo,
) -> Option<InsertResponse> {
    let block = world.world.get_block_or_air(info.block);
    if block == BlockId::AIR {
        return None;
    }

    let item = br.registry().get_from_id(block)?.item.as_ref()?;
    let item_id = ir.get_id(item)?;

    let stack_to_insert = ItemStack {
        item: ItemType {
            id: item_id,
            metadata: ItemMetadata { stack_size_override: None },
        },
        count: 1.try_into().unwrap(),
    };
    inventory.insert(ir, state.selected_slot(), stack_to_insert).ok()
}

fn try_place_block(
    br: &BlockRegistryRes,
    ir: &ItemRegistryRes,
    inventory: &mut Inventory,
    state: &PlayerInventoryState,
    logger: &Logger,
) -> Option<BlockId> {
    let slot = state.selected_slot();
    let stack_in_hand = inventory.get(slot)?;
    let block = ir.def(stack_in_hand.id()).block.as_ref()?.as_str();
    let block_id = br.registry().get_id(block)?;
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
