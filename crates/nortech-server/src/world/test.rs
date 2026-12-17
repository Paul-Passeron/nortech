use std::collections::BTreeMap;

use nortech_base::entities::greeter::Greeter;
use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos,
    registry::{
        Registries,
        blocks::{BlockDef, BlockRegistry},
        entities::{BlockEntityTypeId, BlockEntityTypeRegistry},
        items::ItemRegistry,
        recipes::RecipeRegistry,
        tiers::TierRegistry,
        tool_kinds::ToolKindRegistry,
    },
};

use super::*;

fn block(name: &str, entity: Option<BlockEntityTypeId>) -> BlockDef {
    BlockDef {
        name: name.into(),
        solid: true,
        seethrough: false,
        texture: None,
        item: None,
        entity,
        hardness: Some(1.0),
        tool: None,
        tier: None,
    }
}

/// Registries with `stone` (no entity) and `greeter` (entity) blocks.
fn registries() -> (Registries, BlockEntityTypeRegistry, BlockId, BlockId) {
    let mut block_registry = BlockRegistry::new();
    let mut block_entity_registry = BlockEntityTypeRegistry::new();
    block_entity_registry.insert_entity("greeter", Greeter).ok().unwrap();
    block_registry.insert(block("stone", None)).unwrap();
    block_registry
        .insert(block(
            "greeter",
            Some(block_entity_registry.get_id("greeter").unwrap()),
        ))
        .unwrap();

    let stone = block_registry.get_id("stone").unwrap();
    let greeter = block_registry.get_id("greeter").unwrap();
    let registries = Registries {
        blocks: block_registry,
        items: ItemRegistry::new(),
        recipes: RecipeRegistry::new(),
        tool_kinds: ToolKindRegistry::new(),
        tiers: TierRegistry::new(),
    };
    (registries, block_entity_registry, stone, greeter)
}

/// World with an empty chunk at the origin.
fn world(
    registries: &Registries,
    entities: &BlockEntityTypeRegistry,
) -> ServerWorld {
    let mut world = ServerWorld::empty();
    world.add_chunk_unchecked(
        ChunkPos::new(0, 0, 0),
        Chunk::empty(),
        entities,
        registries,
        &mut Vec::new(),
    );
    world
}

fn entity_count(world: &ServerWorld) -> usize {
    world.block_entities.values().map(BTreeMap::len).sum()
}

#[test]
fn placing_an_entity_block_creates_its_entity() {
    let (registries, entities, _, greeter) = registries();
    let mut world = world(&registries, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());

    assert_eq!(entity_count(&world), 1);
}

#[test]
fn placing_a_plain_block_creates_no_entity() {
    let (registries, entities, stone, _) = registries();
    let mut world = world(&registries, &entities);

    world.set_block(
        BlockPos::new(1, 2, 3),
        stone,
        &entities,
        &registries,
        &mut Vec::new(),
    );

    assert_eq!(entity_count(&world), 0);
}

#[test]
fn replacing_an_entity_block_removes_its_entity() {
    let (registries, entities, stone, greeter) = registries();
    let mut world = world(&registries, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());
    world.set_block(pos, stone, &entities, &registries, &mut Vec::new());

    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn breaking_an_entity_block_removes_its_entity() {
    let (registries, entities, _, greeter) = registries();
    let mut world = world(&registries, &entities);
    let pos = BlockPos::new(1, 2, 3);

    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());
    world.set_block(pos, BlockId::AIR, &entities, &registries, &mut Vec::new());

    assert!(world.entity_at(pos).is_none());
}

#[test]
fn setting_a_block_in_an_ungenerated_chunk_creates_no_entity() {
    let (registries, entities, _, greeter) = registries();
    let mut world = world(&registries, &entities);
    // Chunk (0, 1, 0) was never added.
    let pos = BlockPos::new(1, 16, 1);

    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());

    assert_eq!(world.get_block(pos), None);
    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn adding_a_chunk_creates_entities_for_its_entity_blocks() {
    let (registries, entities, stone, greeter) = registries();
    let mut world = ServerWorld::empty();
    let chunk_pos = ChunkPos::new(2, 0, -1);
    let mut chunk = Chunk::empty();
    let greeter_a = BlockPos::new(0, 0, 0).local();
    let greeter_b = BlockPos::new(5, 6, 7).local();
    chunk.set(greeter_a, greeter);
    chunk.set(greeter_b, greeter);
    chunk.set(BlockPos::new(1, 1, 1).local(), stone);

    world.add_chunk_unchecked(
        chunk_pos,
        chunk,
        &entities,
        &registries,
        &mut Vec::new(),
    );

    assert!(world.entity_at(chunk_pos + greeter_a).is_some());
    assert!(world.entity_at(chunk_pos + greeter_b).is_some());
    assert_eq!(entity_count(&world), 2);
}

#[test]
fn replacing_a_chunk_drops_its_old_entities() {
    let (registries, entities, _, greeter) = registries();
    let mut world = world(&registries, &entities);
    let pos = BlockPos::new(1, 2, 3);
    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());

    world.add_chunk_unchecked(
        ChunkPos::new(0, 0, 0),
        Chunk::empty(),
        &entities,
        &registries,
        &mut Vec::new(),
    );

    assert!(world.entity_at(pos).is_none());
    assert_eq!(entity_count(&world), 0);
}

#[test]
fn unloading_a_chunk_keeps_its_entities() {
    let (registries, entities, _, greeter) = registries();
    let mut world = world(&registries, &entities);
    let pos = BlockPos::new(1, 2, 3);
    world.set_block(pos, greeter, &entities, &registries, &mut Vec::new());

    world.unload_chunk(pos.chunk());

    assert!(!world.is_loaded(pos.chunk()));
    assert!(world.entity_at(pos).is_some());
}
