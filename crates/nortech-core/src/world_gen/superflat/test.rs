use super::*;
use crate::{
    LocalPos,
    registrar::{get_linked_registries, read_world_gen_config},
};

fn registry_path() -> String {
    format!(
        "{}/../nortech-server/assets/registries",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// The registry the server actually uses.
fn registry() -> BlockRegistry {
    get_linked_registries(registry_path()).unwrap().registries.blocks
}

fn superflat(layers: &[(&str, u16)]) -> Superflat {
    let layers = layers
        .iter()
        .map(|&(block, count)| LayerConfig { block: block.into(), count })
        .collect();
    Superflat::new(Config { layers })
}

#[test]
fn layers_continue_in_the_chunk_above() {
    let mut generator =
        superflat(&[("nortech:stone", 15), ("nortech:dirt", 3)]);
    assert_eq!(generator.surface_height(0, 0), 17);

    let registry = registry();
    let stone = registry.get_id("nortech:stone").unwrap();
    let dirt = registry.get_id("nortech:dirt").unwrap();
    for chunk_y in -1..=2 {
        let pos = ChunkPos::new(0, chunk_y, 0);
        let chunk = generator.generate_chunk(pos, &registry);
        for p in LocalPos::all() {
            let expected = match (pos + p).y() {
                0..15 => stone,
                15..18 => dirt,
                _ => BlockId::AIR,
            };
            assert_eq!(chunk.get(p), expected, "at {:?}", pos + p);
        }
    }
}

#[test]
fn no_layers_is_an_empty_world() {
    let mut generator = superflat(&[]);
    assert_eq!(generator.surface_height(0, 0), -1);

    let chunk = generator.generate_chunk(ChunkPos::new(0, 0, 0), &registry());
    assert!(LocalPos::all().all(|p| chunk.get(p) == BlockId::AIR));
}
