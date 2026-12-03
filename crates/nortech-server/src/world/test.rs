use std::collections::BTreeMap;

use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos,
    entities::greeter::Greeter,
    registry::{
        blocks::{BlockDef, BlockRegistry},
        entities::{
            BlockEntityTypeEntry, BlockEntityTypeId, BlockEntityTypeRegistry,
        },
    },
};

use super::ServerWorld;

fn block(name: &str, entity: Option<BlockEntityTypeId>) -> BlockDef {
    BlockDef {
        name: name.into(),
        solid: true,
        texture: None,
        item: None,
        entity,
    }
}

/// Registry with `stone` (no entity) and `greeter` (entity).
fn registry() -> (BlockRegistry, BlockEntityTypeRegistry, BlockId, BlockId) {
    let mut block_registry = BlockRegistry::new();
    let mut block_entity_registry = BlockEntityTypeRegistry::new();
    block_entity_registry
        .insert(BlockEntityTypeEntry {
            name: "greeter".to_owned(),
            ty: Box::new(Greeter),
        })
        .ok()
        .unwrap();

    block_registry.registry_mut().insert(block("stone", None)).unwrap();
    block_registry
        .registry_mut()
        .insert(block(
            "greeter",
            Some(block_entity_registry.get_id("greeter").unwrap()),
        ))
        .unwrap();

    let stone = block_registry.registry().get_id("stone").unwrap();
    let greeter = block_registry.registry().get_id("greeter").unwrap();
    (block_registry, block_entity_registry, stone, greeter)
}

/// World with an empty chunk at the origin.
fn world(
    registry: &BlockRegistry,
    entities: &BlockEntityTypeRegistry,
) -> ServerWorld {
    let mut world = ServerWorld::empty();
    world.add_chunk_unchecked(
        ChunkPos::new(0, 0, 0),
        Chunk::empty(),
        registry,
        entities,
    );
    world
}

fn entity_count(world: &ServerWorld) -> usize {
    world.block_entities.values().map(BTreeMap::len).sum()
}

#[test]
fn placing_an_entity_block_creates_its_entity() {
    let (registry, entities, _, greeter) = registry();
    let mut world = world(&registry, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &registry, &entities);

    assert_eq!(entity_count(&world), 1);
}

#[test]
fn placing_a_plain_block_creates_no_entity() {
    let (registry, entities, stone, _) = registry();
    let mut world = world(&registry, &entities);

    world.set_block(BlockPos::new(1, 2, 3), stone, &registry, &entities);

    assert_eq!(entity_count(&world), 0);
}

#[test]
fn replacing_an_entity_block_removes_its_entity() {
    let (registry, entities, stone, greeter) = registry();
    let mut world = world(&registry, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &registry, &entities);
    world.set_block(pos, stone, &registry, &entities);

    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn breaking_an_entity_block_removes_its_entity() {
    let (registry, entities, _, greeter) = registry();
    let mut world = world(&registry, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &registry, &entities);
    world.set_block(pos, BlockId::AIR, &registry, &entities);

    assert!(world.entity_at(pos).is_none());
}

#[test]
fn setting_a_block_in_an_ungenerated_chunk_creates_no_entity() {
    let (registry, entities, _, greeter) = registry();
    let mut world = world(&registry, &entities);
    // Chunk (0, 1, 0) was never added.
    let pos = BlockPos::new(1, 16, 1);

    world.set_block(pos, greeter, &registry, &entities);

    assert_eq!(world.get_block(pos), None);
    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn adding_a_chunk_creates_entities_for_its_entity_blocks() {
    let (registry, entities, stone, greeter) = registry();
    let mut world = ServerWorld::empty();
    let chunk_pos = ChunkPos::new(2, 0, -1);
    let mut chunk = Chunk::empty();
    let greeter_a = BlockPos::new(0, 0, 0).local();
    let greeter_b = BlockPos::new(5, 6, 7).local();
    chunk.set(greeter_a, greeter);
    chunk.set(greeter_b, greeter);
    chunk.set(BlockPos::new(1, 1, 1).local(), stone);

    world.add_chunk_unchecked(chunk_pos, chunk, &registry, &entities);

    assert!(world.entity_at(chunk_pos + greeter_a).is_some());
    assert!(world.entity_at(chunk_pos + greeter_b).is_some());
    assert_eq!(entity_count(&world), 2);
}

#[test]
fn replacing_a_chunk_drops_its_old_entities() {
    let (registry, entities, _, greeter) = registry();
    let mut world = world(&registry, &entities);
    let pos = BlockPos::new(1, 2, 3);
    world.set_block(pos, greeter, &registry, &entities);

    world.add_chunk_unchecked(
        ChunkPos::new(0, 0, 0),
        Chunk::empty(),
        &registry,
        &entities,
    );

    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn unloading_a_chunk_keeps_its_entities() {
    let (registry, entities, _, greeter) = registry();
    let mut world = world(&registry, &entities);
    let pos = BlockPos::new(1, 2, 3);
    world.set_block(pos, greeter, &registry, &entities);

    world.unload_chunk(pos.chunk());

    assert!(!world.is_loaded(pos.chunk()));
    assert!(world.entity_at(pos).is_some());
}
