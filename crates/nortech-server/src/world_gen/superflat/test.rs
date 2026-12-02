use nortech_core::LocalPos;

use super::*;

#[test]
fn default_is_dirt_under_grass() {
    let mut generator = Superflat::default();
    assert_eq!(generator.surface_height(0, 0), 7);

    let registry = BlockRegistry::default();
    let dirt = registry.registry().get_id("dirt").unwrap();
    let grass = registry.registry().get_id("grass").unwrap();
    let chunk = generator.generate_chunk(ChunkPos::new(0, 0, 0), &registry);
    for p in LocalPos::all() {
        let expected = match p.y() {
            0..7 => dirt,
            7 => grass,
            _ => BlockId::AIR,
        };
        assert_eq!(chunk.get(p), expected, "at {p:?}");
    }
}

#[test]
fn stack_starts_above_the_top_layer() {
    let generator =
        Superflat::empty().stack(Some("stone"), 2).stack(Some("dirt"), 3);
    assert_eq!(generator.surface_height(0, 0), 4);
    assert_eq!(generator.slice[1].as_deref(), Some("stone"));
    assert_eq!(generator.slice[2].as_deref(), Some("dirt"));
}

#[test]
fn stack_stops_at_the_chunk_top() {
    let generator = Superflat::empty()
        .stack(Some("stone"), CHUNK_SIZE as usize - 1)
        .stack(Some("dirt"), 5);
    assert_eq!(generator.surface_height(0, 0), CHUNK_SIZE - 1);
    assert_eq!(
        generator.slice[CHUNK_SIZE as usize - 1].as_deref(),
        Some("dirt")
    );
}
