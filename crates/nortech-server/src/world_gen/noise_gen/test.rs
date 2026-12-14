use std::{collections::HashMap, ops::Range};

use super::*;
use crate::{registry::get_linked_registries, world_gen::noise_gen::trees};

fn registry_path(name: &str) -> String {
    format!("{}/assets/registries/{}", env!("CARGO_MANIFEST_DIR"), name)
}

/// The registry the server actually uses.
fn registry() -> BlockRegistry {
    get_linked_registries(
        registry_path("blocks.ron"),
        registry_path("items.ron"),
        registry_path("recipes.ron"),
        registry_path("tool_kinds.ron"),
        registry_path("tiers.ron"),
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
                vec![
                    BlockId::AIR,
                    r.get_id("log").unwrap(),
                    r.get_id("leaves").unwrap(),
                ]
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

fn tree_blocks(
    generator: &NoiseGen,
    x_range: Range<i32>,
    z_range: Range<i32>,
) -> Vec<(BlockPos, TreePart)> {
    let mut trees = Vec::new();
    for cx in x_range {
        for cz in z_range.clone() {
            trees.extend(generator.trees_reaching(ChunkPos::new(cx, 0, cz)));
        }
    }
    trees.sort_unstable();
    trees.dedup();
    trees
        .into_iter()
        .flat_map(|(x, base_y, z, height)| {
            trees::shape(height).into_iter().map(move |((dx, dy, dz), part)| {
                (BlockPos::new(x + dx, base_y + dy, z + dz), part)
            })
        })
        .collect()
}

#[test]
fn hash_is_stable() {
    assert_eq!(trees::hash(0, 0, 0), trees::hash(0, 0, 0));
    assert_ne!(trees::hash(0, 0, 0), trees::hash(1, 0, 0));
    assert_ne!(trees::hash(0, 1, 0), trees::hash(0, 0, 1));
    assert_ne!(trees::hash(0, -1, 0), trees::hash(0, 1, 0));
}

#[test]
fn candidates_stay_in_their_cell_with_a_leaf_margin() {
    for cx in -20..20 {
        for cz in -20..20 {
            let Some(tree) = trees::candidate(99, cx, cz) else { continue };
            let (lx, lz) = (
                tree.x - cx * trees::TREE_CELL,
                tree.z - cz * trees::TREE_CELL,
            );
            let margin =
                trees::LEAF_RADIUS..trees::TREE_CELL - trees::LEAF_RADIUS;
            assert!(margin.contains(&lx) && margin.contains(&lz));
            assert!(
                (trees::TRUNK_MIN..=trees::TRUNK_MAX)
                    .contains(&tree.trunk_height)
            );
        }
    }
}

#[test]
fn some_cells_have_trees_and_some_dont() {
    let count =
        (0..100).filter(|&c| trees::candidate(3, c, 7).is_some()).count();
    assert!((10..90).contains(&count), "{count}/100 cells have a tree");
}

#[test]
fn shape_has_no_duplicates_and_trunk_first() {
    for height in trees::TRUNK_MIN..=trees::TRUNK_MAX {
        let shape = trees::shape(height);
        let mut offsets: Vec<_> = shape.iter().map(|(o, _)| *o).collect();
        offsets.sort_unstable();
        offsets.dedup();
        assert_eq!(offsets.len(), shape.len());

        let logs = shape.iter().take_while(|(_, p)| *p == TreePart::Log);
        assert_eq!(logs.count() as i32, height);
        // 2 × (25 - 4 corners - trunk) + (9 - 4 corners - trunk) + 1
        let leaves = shape.len() as i32 - height;
        assert_eq!(leaves, 2 * 20 + 4 + 1);
    }
}

#[test]
fn trees_are_identical_across_chunk_borders() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    let log = r.get_id("log").unwrap();
    let leaves = r.get_id("leaves").unwrap();
    let blocks = tree_blocks(&generator, -3..3, -3..3);
    assert!(!blocks.is_empty(), "no trees around the origin");

    let mut chunks = HashMap::new();
    let mut crossing = false;
    for (pos, part) in &blocks {
        let chunk = chunks
            .entry(pos.chunk())
            .or_insert_with(|| generator.generate_chunk(pos.chunk(), &r))
            .get(pos.local());
        let terrain = generator.terrain_chunk(pos.chunk(), &r).get(pos.local());
        let expected = match (terrain == BlockId::AIR, part) {
            (false, _) => terrain,
            (true, TreePart::Log) => log,
            (true, TreePart::Leaves) => leaves,
        };
        assert_eq!(chunk, expected, "wrong block at {pos:?}");
        crossing |= pos.local().x() == 0 || pos.local().z() == 0;
    }
    assert!(crossing, "no tree crosses a chunk border, test proves nothing");
}

#[test]
fn trees_only_grow_on_grass() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    let grass = r.get_id("grass").unwrap();
    for (pos, part) in tree_blocks(&generator, -3..3, -3..3) {
        let below = BlockPos::new(pos.x(), pos.y() - 1, pos.z());
        let is_base = part == TreePart::Log
            && pos.y() == generator.surface_height(pos.x(), pos.z()) + 1;
        if is_base {
            let chunk = generator.generate_chunk(below.chunk(), &r);
            assert_eq!(chunk.get(below.local()), grass);
        }
    }
}

#[test]
fn trees_never_replace_terrain() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    for cx in -2..2 {
        for cz in -2..2 {
            for cy in -1..3 {
                let pos = ChunkPos::new(cx, cy, cz);
                let terrain = generator.terrain_chunk(pos, &r);
                let full = generator.generate_chunk(pos, &r);
                for p in LocalPos::all() {
                    if terrain.get(p) != BlockId::AIR {
                        assert_eq!(terrain.get(p), full.get(p));
                    }
                }
            }
        }
    }
}

#[test]
fn spawn_is_clear_of_trees() {
    let r = trees::SPAWN_CLEAR_RADIUS;
    for seed in 0..50 {
        let generator = NoiseGen { tree_seed: seed, ..NoiseGen::new(7) };
        for (pos, _) in tree_blocks(&generator, -1..1, -1..1) {
            assert!(
                pos.x().abs() > r || pos.z().abs() > r,
                "tree block at {pos:?} with tree seed {seed}"
            );
        }
    }
}
