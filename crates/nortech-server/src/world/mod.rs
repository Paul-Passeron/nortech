use std::collections::BTreeMap;

use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, LocalPos, World, WorldStore,
    entities::{BlockCtx, BlockEntity},
    registry::{blocks::BlockRegistry, entities::BlockEntityTypeRegistry},
};

use crate::Server;

#[cfg(test)]
mod test;

pub struct ServerWorld {
    world: World,
    block_entities:
        BTreeMap<ChunkPos, BTreeMap<LocalPos, Box<dyn BlockEntity>>>,
}

impl ServerWorld {
    pub fn empty() -> Self {
        Self { world: World::empty(), block_entities: BTreeMap::new() }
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
        blocks: &BlockRegistry,
        entities: &BlockEntityTypeRegistry,
    ) -> bool {
        if !self.world.set_block(pos, block) {
            return false;
        }
        if let Some(mut removed) = self.remove_entity(pos) {
            removed.on_removed(&mut BlockCtx::new(pos));
        }
        if let Some(entity) = blocks.get_default_entity(entities, block) {
            self.insert_entity(pos, entity);
        }
        true
    }

    #[inline]
    fn remove_entity(&mut self, pos: BlockPos) -> Option<Box<dyn BlockEntity>> {
        self.block_entities.get_mut(&pos.chunk())?.remove(&pos.local())
    }

    #[inline]
    fn insert_entity(&mut self, pos: BlockPos, entity: Box<dyn BlockEntity>) {
        if let Some(mut removed_entity) = self.remove_entity(pos) {
            removed_entity.as_mut().on_removed(&mut BlockCtx::new(pos));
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
    pub fn mut_entity_at(
        &mut self,
        pos: BlockPos,
    ) -> Option<&mut dyn BlockEntity> {
        self.block_entities
            .get_mut(&pos.chunk())?
            .get_mut(&pos.local())
            .map(AsMut::as_mut)
    }

    pub fn chunks(&self) -> impl Iterator<Item = (ChunkPos, &Chunk)> {
        self.world.chunks()
    }

    pub fn unload_chunk(&mut self, pos: ChunkPos) -> bool {
        // Do not remove entities !
        self.world.unload_chunk(pos)
    }

    pub fn load_chunk(&mut self, pos: ChunkPos) -> bool {
        self.world.load_chunk(pos)
    }

    pub fn add_chunk_unchecked(
        &mut self,
        pos: ChunkPos,
        chunk: Chunk,
        blocks: &BlockRegistry,
        entities: &BlockEntityTypeRegistry,
    ) {
        if let Some(removed_entities) = self.block_entities.remove(&pos) {
            for (lpos, mut entity) in removed_entities {
                entity.as_mut().on_removed(&mut BlockCtx::new(pos + lpos));
            }
        }
        LocalPos::all()
            .map(|p| (pos + p, chunk.get(p)))
            .filter_map(|(p, b)| {
                Some((p, blocks.get_default_entity(entities, b)?))
            })
            .for_each(|(p, e)| self.insert_entity(p, e));
        self.world.add_chunk_unchecked(pos, chunk);
    }

    pub const fn store(&self) -> &WorldStore {
        self.world.store()
    }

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

    /// Also closes the menus open on the block it replaces.
    pub fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        let changed = self.world.set_block(
            pos,
            block,
            &self.registries.blocks,
            &self.entities,
        );
        if changed {
            self.close_menus_at(pos);
        }
        changed
    }

    pub fn add_chunk_unchecked(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.world.add_chunk_unchecked(
            pos,
            chunk,
            &self.registries.blocks,
            &self.entities,
        );
    }
}
