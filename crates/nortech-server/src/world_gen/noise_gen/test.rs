use super::*;
use crate::registry::get_linked_registries;

/// The registry the server actually uses.
fn registry() -> BlockRegistry {
    get_linked_registries(
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/registries/blocks.ron"),
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/registries/items.ron"),
        concat!(env!("CARGO_MANIFEST_DIR"), "/assets/registries/recipes.ron"),
    )
    .unwrap()
    .0
    .blocks
}

#[test]
fn same_seed_same_chunk() {
    let pos = ChunkPos::new(3, 0, -2);
    let r = registry();
    let a = NoiseGen::new(42).generate_chunk(pos, &r);
    let b = NoiseGen::new(42).generate_chunk(pos, &r);
    assert!(LocalPos::all().all(|p| a.get(p) == b.get(p)));
}

#[test]
fn columns_are_air_above_dirt_above_stone() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    for chunk_y in -3..=3 {
        let pos = ChunkPos::new(1, chunk_y, 1);
        let chunk = generator.generate_chunk(pos, &r);
        for p in LocalPos::all() {
            let surface =
                generator.surface_height((pos + p).x(), (pos + p).z());
            let y = (pos + p).y();
            let expected = if y > surface {
                vec![BlockId::AIR]
            } else if y > surface - DIRT_DEPTH {
                vec![r.get_id("dirt").unwrap(), r.get_id("grass").unwrap()]
            } else if (MIN_IRON_ORE_SPAWN..MAX_IRON_ORE_SPAWN).contains(&y) {
                vec![
                    r.get_id("stone").unwrap(),
                    r.get_id("iron_ore").unwrap(),
                    r.get_id("coal_ore").unwrap(),
                ]
            } else {
                vec![r.get_id("stone").unwrap()]
            };
            assert!(expected.contains(&chunk.get(p)));
        }
    }
}

#[test]
fn iron_ore_spawns_in_underground_chunks() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    let iron_ore = r.get_id("iron_ore").unwrap();
    // y in -48..-32: below any surface, and overlapping the ore band.
    let found = (-2..2).any(|x| {
        (-2..2).any(|z| {
            let chunk = generator.generate_chunk(ChunkPos::new(x, -3, z), &r);
            LocalPos::all().any(|p| chunk.get(p) == iron_ore)
        })
    });
    assert!(found, "no iron ore in 16 underground chunks");
}

#[test]
fn iron_ore_is_rare() {
    let generator = NoiseGen::new(7);
    let mut ore = 0;
    let mut total = 0;
    for x in -32..32 {
        for z in -32..32 {
            for y in MIN_IRON_ORE_SPAWN..MAX_IRON_ORE_SPAWN {
                total += 1;
                if generator.iron_ore(BlockPos::new(x, y, z)) {
                    ore += 1;
                }
            }
        }
    }
    let ratio = f64::from(ore) / f64::from(total);
    assert!(ratio < 0.15, "{:.1}% of the ore band is ore", ratio * 100.0);
}

#[test]
fn surface_is_continuous_across_chunk_borders() {
    let generator = NoiseGen::new(1234);
    // Neighbouring columns never differ by more than a couple of blocks,
    // including across chunk borders (x = 15 -> 16).
    for x in -64..64 {
        let step = (generator.surface_height(x + 1, 5)
            - generator.surface_height(x, 5))
        .abs();
        assert!(step <= 2, "cliff of {step} blocks at x = {x}");
    }
}

#[test]
fn big_seeds_do_not_overflow() {
    let _ = NoiseGen::new(u32::MAX);
}
