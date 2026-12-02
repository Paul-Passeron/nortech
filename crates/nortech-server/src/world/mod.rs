use std::collections::BTreeMap;

use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, LocalPos, World, WorldStore,
    entities::BlockEntity, registry::blocks::BlockRegistry,
};

use crate::Server;

#[cfg(test)]
mod test;

pub struct ServerWorld {
    world: World,
    block_entities: BTreeMap<ChunkPos, BTreeMap<LocalPos, BlockEntity>>,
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
        registry: &BlockRegistry,
    ) {
        if !self.world.set_block(pos, block) {
            return;
        }
        self.remove_entity(pos);
        if let Some(entity) = registry.get_default_entity(block) {
            self.insert_entity(pos, entity);
        }
    }

    #[inline]
    fn remove_entity(&mut self, pos: BlockPos) -> Option<BlockEntity> {
        self.block_entities.get_mut(&pos.chunk())?.remove(&pos.local())
    }

    #[inline]
    fn insert_entity(&mut self, pos: BlockPos, entity: BlockEntity) {
        let _removed_entity = self.remove_entity(pos);
        self.block_entities
            .entry(pos.chunk())
            .or_default()
            .insert(pos.local(), entity);
    }

    #[inline]
    #[allow(unused)]
    fn entity_at(&self, pos: BlockPos) -> Option<&BlockEntity> {
        self.block_entities.get(&pos.chunk())?.get(&pos.local())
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
        registry: &BlockRegistry,
    ) {
        let _removed_entities = self.block_entities.remove(&pos);
        LocalPos::all()
            .map(|p| (pos + p, chunk.get(p)))
            .filter_map(|(p, b)| Some((p, registry.get_default_entity(b)?)))
            .for_each(|(p, e)| self.insert_entity(p, e));
        self.world.add_chunk_unchecked(pos, chunk)
    }

    pub fn store(&self) -> &WorldStore {
        self.world.store()
    }

    pub fn current_entities(
        &mut self,
    ) -> impl Iterator<Item = (BlockPos, &mut BlockEntity)> {
        self.block_entities
            .iter_mut()
            .filter(|(pos, _)| self.world.is_loaded(**pos))
            .flat_map(|(bpos, entities)| {
                entities.iter_mut().map(|(pos, entity)| (*bpos + *pos, entity))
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

    pub fn set_block(&mut self, pos: BlockPos, block: BlockId) {
        self.world.set_block(pos, block, &self.registries.blocks);
    }

    pub fn add_chunk_unchecked(&mut self, pos: ChunkPos, chunk: Chunk) {
        self.world.add_chunk_unchecked(pos, chunk, &self.registries.blocks);
    }
}
