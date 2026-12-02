use std::collections::BTreeMap;

use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, LocalPos, World, WorldStore,
    entities::BlockEntity, registry::blocks::BlockRegistry,
};

use crate::Server;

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

#[cfg(test)]
mod test {
    use nortech_core::{
        BlockId, BlockPos, Chunk, ChunkPos,
        entities::BlockEntity,
        registry::blocks::{BlockDef, BlockRegistry},
    };

    use super::ServerWorld;
    use nortech_core::entities::BlockEntityKind;

    fn block(name: &str, entity: Option<BlockEntityKind>) -> BlockDef {
        BlockDef {
            name: name.into(),
            solid: true,
            texture: None,
            item: None,
            entity,
        }
    }

    /// Registry with `stone` (no entity) and `greeter` (entity).
    fn registry() -> (BlockRegistry, BlockId, BlockId) {
        let registry = BlockRegistry::try_from(vec![
            block("stone", None),
            block("greeter", Some(BlockEntityKind::Greeter)),
        ])
        .unwrap();
        let stone = registry.registry().get_id("stone").unwrap();
        let greeter = registry.registry().get_id("greeter").unwrap();
        (registry, stone, greeter)
    }

    /// World with an empty chunk at the origin.
    fn world(registry: &BlockRegistry) -> ServerWorld {
        let mut world = ServerWorld::empty();
        world.add_chunk_unchecked(
            ChunkPos::new(0, 0, 0),
            Chunk::empty(),
            registry,
        );
        world
    }

    fn entity_count(world: &ServerWorld) -> usize {
        world.block_entities.values().map(|chunk| chunk.len()).sum()
    }

    #[test]
    fn placing_an_entity_block_creates_its_entity() {
        let (registry, _, greeter) = registry();
        let mut world = world(&registry);
        let pos = BlockPos::new(1, 2, 3);

        world.set_block(pos, greeter, &registry);

        assert!(matches!(world.entity_at(pos), Some(BlockEntity::Greeter(_))));
        assert_eq!(entity_count(&world), 1);
    }

    #[test]
    fn placing_a_plain_block_creates_no_entity() {
        let (registry, stone, _) = registry();
        let mut world = world(&registry);

        world.set_block(BlockPos::new(1, 2, 3), stone, &registry);

        assert_eq!(entity_count(&world), 0);
    }

    #[test]
    fn replacing_an_entity_block_removes_its_entity() {
        let (registry, stone, greeter) = registry();
        let mut world = world(&registry);
        let pos = BlockPos::new(1, 2, 3);

        world.set_block(pos, greeter, &registry);
        world.set_block(pos, stone, &registry);

        assert!(world.entity_at(pos).is_none());
        assert_eq!(entity_count(&world), 0);
    }

    #[test]
    fn breaking_an_entity_block_removes_its_entity() {
        let (registry, _, greeter) = registry();
        let mut world = world(&registry);
        let pos = BlockPos::new(1, 2, 3);

        world.set_block(pos, greeter, &registry);
        world.set_block(pos, BlockId::AIR, &registry);

        assert!(world.entity_at(pos).is_none());
    }

    #[test]
    fn setting_a_block_in_an_ungenerated_chunk_creates_no_entity() {
        let (registry, _, greeter) = registry();
        let mut world = world(&registry);
        // Chunk (0, 1, 0) was never added.
        let pos = BlockPos::new(1, 16, 1);

        world.set_block(pos, greeter, &registry);

        assert_eq!(world.get_block(pos), None);
        assert!(world.entity_at(pos).is_none());
        assert_eq!(entity_count(&world), 0);
    }

    #[test]
    fn adding_a_chunk_creates_entities_for_its_entity_blocks() {
        let (registry, stone, greeter) = registry();
        let mut world = ServerWorld::empty();
        let chunk_pos = ChunkPos::new(2, 0, -1);
        let mut chunk = Chunk::empty();
        let greeter_a = BlockPos::new(0, 0, 0).local();
        let greeter_b = BlockPos::new(5, 6, 7).local();
        chunk.set(greeter_a, greeter);
        chunk.set(greeter_b, greeter);
        chunk.set(BlockPos::new(1, 1, 1).local(), stone);

        world.add_chunk_unchecked(chunk_pos, chunk, &registry);

        assert!(world.entity_at(chunk_pos + greeter_a).is_some());
        assert!(world.entity_at(chunk_pos + greeter_b).is_some());
        assert_eq!(entity_count(&world), 2);
    }

    #[test]
    fn replacing_a_chunk_drops_its_old_entities() {
        let (registry, _, greeter) = registry();
        let mut world = world(&registry);
        let pos = BlockPos::new(1, 2, 3);
        world.set_block(pos, greeter, &registry);

        world.add_chunk_unchecked(
            ChunkPos::new(0, 0, 0),
            Chunk::empty(),
            &registry,
        );

        assert!(world.entity_at(pos).is_none());
        assert_eq!(entity_count(&world), 0);
    }

    #[test]
    fn unloading_a_chunk_keeps_its_entities() {
        let (registry, _, greeter) = registry();
        let mut world = world(&registry);
        let pos = BlockPos::new(1, 2, 3);
        world.set_block(pos, greeter, &registry);

        world.unload_chunk(pos.chunk());

        assert!(!world.is_loaded(pos.chunk()));
        assert!(world.entity_at(pos).is_some());
    }
}
