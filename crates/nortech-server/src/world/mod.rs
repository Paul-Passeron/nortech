use std::{collections::BTreeMap, num::NonZeroU32};

use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, LocalPos, World, WorldStore,
    entities::{BlockCtx, BlockEntity, WorldCmd},
    items::{ItemMetadata, ItemStack, ItemType, dropped::DroppedItem},
    protocol::DroppedItemId,
    registry::{Registries, entities::BlockEntityTypeRegistry},
};

use crate::Server;

#[cfg(test)]
mod test;

pub struct ServerWorld {
    world: World,
    block_entities:
        BTreeMap<ChunkPos, BTreeMap<LocalPos, Box<dyn BlockEntity>>>,
    dropped_items: BTreeMap<DroppedItemId, DroppedItem>,
    next_id: DroppedItemId,
}

impl ServerWorld {
    pub fn empty() -> Self {
        Self {
            world: World::empty(),
            block_entities: BTreeMap::new(),
            dropped_items: BTreeMap::new(),
            next_id: DroppedItemId::default(),
        }
    }

    pub const fn world(&self) -> &World {
        &self.world
    }

    pub fn is_loaded(&self, chunk: ChunkPos) -> bool {
        self.world.is_loaded(chunk)
    }

    pub fn get_block_or_air(&self, pos: BlockPos) -> BlockId {
        self.world.get_block_or_air(pos)
    }

    pub fn get_block(&self, pos: BlockPos) -> Option<BlockId> {
        self.world.get_block(pos)
    }

    pub fn set_block(
        &mut self,
        pos: BlockPos,
        block: BlockId,
        entities: &BlockEntityTypeRegistry,
        registries: &Registries,
        cmds: &mut Vec<WorldCmd>,
    ) -> bool {
        if !self.world.set_block(pos, block) {
            return false;
        }
        if let Some(mut removed) = self.remove_entity(pos) {
            removed.on_removed(&mut BlockCtx::new(
                pos,
                self.world(),
                registries,
                cmds,
            ));
        }
        if let Some(entity) =
            registries.blocks.get_default_entity(entities, block)
        {
            self.insert_entity(pos, entity, registries, cmds);
        }
        true
    }

    #[inline]
    fn remove_entity(&mut self, pos: BlockPos) -> Option<Box<dyn BlockEntity>> {
        self.block_entities.get_mut(&pos.chunk())?.remove(&pos.local())
    }

    #[inline]
    fn insert_entity(
        &mut self,
        pos: BlockPos,
        entity: Box<dyn BlockEntity>,
        registries: &Registries,
        cmds: &mut Vec<WorldCmd>,
    ) {
        if let Some(mut removed_entity) = self.remove_entity(pos) {
            removed_entity.as_mut().on_removed(&mut BlockCtx::new(
                pos,
                &self.world,
                registries,
                cmds,
            ));
        }

        self.block_entities
            .entry(pos.chunk())
            .or_default()
            .insert(pos.local(), entity);
    }

    #[inline]
    #[allow(unused)]
    pub fn entity_at(&self, pos: BlockPos) -> Option<&dyn BlockEntity> {
        self.block_entities
            .get(&pos.chunk())?
            .get(&pos.local())
            .map(AsRef::as_ref)
    }

    #[inline]
    #[allow(unused)]
    pub fn mut_entity_at_and_world(
        &mut self,
        pos: BlockPos,
    ) -> Option<(&World, &mut dyn BlockEntity)> {
        self.block_entities
            .get_mut(&pos.chunk())?
            .get_mut(&pos.local())
            .map(|val| (&self.world, val.as_mut()))
    }

    pub fn chunks(&self) -> impl Iterator<Item = (ChunkPos, &Chunk)> {
        self.world.chunks()
    }

    pub fn unload_chunk(&mut self, pos: ChunkPos) -> bool {
        // Do not remove entities or dropped items !
        self.world.unload_chunk(pos)
    }

    pub fn load_chunk(&mut self, pos: ChunkPos) -> bool {
        self.world.load_chunk(pos)
    }

    pub fn add_chunk_unchecked(
        &mut self,
        pos: ChunkPos,
        chunk: Chunk,
        entities: &BlockEntityTypeRegistry,
        registries: &Registries,
        cmds: &mut Vec<WorldCmd>,
    ) {
        let mut block_ctx =
            BlockCtx::new(pos.origin(), &self.world, registries, cmds);
        if let Some(removed_entities) = self.block_entities.remove(&pos) {
            for (lpos, mut entity) in removed_entities {
                block_ctx.pos = pos + lpos;
                entity.as_mut().on_removed(&mut block_ctx);
            }
        }
        LocalPos::all()
            .map(|p| (pos + p, chunk.get(p)))
            .filter_map(|(p, b)| {
                Some((p, registries.blocks.get_default_entity(entities, b)?))
            })
            .for_each(|(p, e)| self.insert_entity(p, e, registries, cmds));
        self.world.add_chunk_unchecked(pos, chunk);
    }

    pub const fn store(&self) -> &WorldStore {
        self.world.store()
    }

    pub fn current_entities_and_world(
        &mut self,
    ) -> (&World, impl Iterator<Item = (BlockPos, &mut dyn BlockEntity)>) {
        (
            &self.world,
            self.block_entities
                .iter_mut()
                .filter(|(pos, _)| self.world.is_loaded(**pos))
                .flat_map(|(bpos, entities)| {
                    entities
                        .iter_mut()
                        .map(|(pos, entity)| (*bpos + *pos, entity.as_mut()))
                }),
        )
    }

    #[allow(unused)]
    pub fn current_entities(
        &mut self,
    ) -> impl Iterator<Item = (BlockPos, &mut dyn BlockEntity)> {
        self.block_entities
            .iter_mut()
            .filter(|(pos, _)| self.world.is_loaded(**pos))
            .flat_map(|(bpos, entities)| {
                entities
                    .iter_mut()
                    .map(|(pos, entity)| (*bpos + *pos, entity.as_mut()))
            })
    }

    pub fn dropped_items(&self) -> impl Iterator<Item = DroppedItemId> + '_ {
        self.dropped_items.keys().copied()
    }

    pub fn get_dropped_item(&self, id: DroppedItemId) -> Option<&DroppedItem> {
        self.dropped_items.get(&id)
    }

    pub fn set_dropped_item_count(
        &mut self,
        id: DroppedItemId,
        count: NonZeroU32,
    ) {
        let Some(dropped) = self.dropped_items.get_mut(&id) else { return };
        dropped.set_count(count);
    }

    pub fn remove_dropped_item(&mut self, dropped_id: DroppedItemId) {
        self.dropped_items.remove(&dropped_id);
    }

    pub fn dropped_items_and_world(
        &mut self,
    ) -> (&World, impl Iterator<Item = (DroppedItemId, &mut DroppedItem)>) {
        (
            &self.world,
            self.dropped_items
                .iter_mut()
                .filter(|(_, dropped)| {
                    self.world.is_loaded(dropped.chunk_pos())
                })
                .map(|(id, dropped)| (*id, dropped)),
        )
    }

    pub fn add_dropped_item(&mut self, item: DroppedItem) -> DroppedItemId {
        let id = self.next_id;
        self.next_id = self.next_id.next();
        self.dropped_items.insert(id, item);
        id
    }
}

impl Server {
    pub fn is_loaded(&self, chunk: ChunkPos) -> bool {
        self.world.is_loaded(chunk)
    }

    pub fn get_block_or_air(&self, pos: BlockPos) -> BlockId {
        self.world.get_block_or_air(pos)
    }

    pub fn get_block(&self, pos: BlockPos) -> Option<BlockId> {
        self.world.get_block(pos)
    }

    fn on_set_block_change(
        &mut self,
        pos: BlockPos,
        previous_block: BlockId,
        new_block: BlockId,
        drop: bool,
    ) {
        self.close_menus_at(pos);
        if previous_block == BlockId::AIR {
            return;
        }
        if new_block == BlockId::AIR {
            self.remove_breakings_at(pos);
        } else {
            self.reset_breakings_at(pos);
        }

        if drop {
            let Some(stack) = self.get_item_stack_for_block(previous_block)
            else {
                return;
            };
            let id = self.world.add_dropped_item(DroppedItem::new(
                stack,
                pos.as_vec3() + Vec3::splat(0.5),
                Vec3::ZERO,
            ));
            self.announce_dropped_item(id);
        }
    }

    fn get_item_stack_for_block(
        &self,
        previous_block: BlockId,
    ) -> Option<ItemStack> {
        let item = self.registries.blocks.get_from_id(previous_block)?.item?;
        let stack = ItemStack {
            item: ItemType {
                id: item,
                metadata: ItemMetadata { stack_size_override: None },
            },
            count: 1.try_into().unwrap(),
        };
        Some(stack)
    }

    /// Also closes the menus open on the block it replaces.
    pub fn set_block(
        &mut self,
        pos: BlockPos,
        block: BlockId,
        drop_previous: bool,
    ) -> bool {
        let previous_block = self.get_block_or_air(pos);
        let changed = self.world.set_block(
            pos,
            block,
            &self.entities,
            &self.registries,
            &mut self.cmds,
        );
        if changed {
            self.on_set_block_change(pos, previous_block, block, drop_previous);
        }
        changed
    }

    pub fn add_chunk_unchecked(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.world.add_chunk_unchecked(
            pos,
            chunk,
            &self.entities,
            &self.registries,
            &mut self.cmds,
        );
    }
}
