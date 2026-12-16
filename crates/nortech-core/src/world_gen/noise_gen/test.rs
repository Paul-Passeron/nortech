use std::{collections::HashMap, ops::Range, path::Path};

use super::*;
use crate::{
    entities::{
        crafting_table::CraftingTable, furnace::Furnace, greeter::Greeter,
    },
    registrar::{Registrar, error::RegistrarError},
    registry::{Registries, entities::BlockEntityTypeRegistry},
};

fn registry_path() -> String {
    format!(
        "{}/../nortech-server/assets/registries",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn get_linked_registries(
    data_dir: impl AsRef<Path>,
) -> Result<(Registries, BlockEntityTypeRegistry), Vec<RegistrarError>> {
    let mut r = Registrar::new();
    r.add_data_dir("nortech", data_dir)?;
    r.register_entity("nortech", "greeter", Greeter).map_err(|x| vec![x])?;
    r.register_entity("nortech", "furnace", Furnace).map_err(|x| vec![x])?;
    r.register_entity("nortech", "crafting_table", CraftingTable)
        .map_err(|x| vec![x])?;
    r.link()
}

/// The registry the server actually uses.
fn registry() -> BlockRegistry {
    get_linked_registries(registry_path()).unwrap().0.blocks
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
                    r.get_id("nortech:log").unwrap(),
                    r.get_id("nortech:leaves").unwrap(),
                ]
            } else if y > surface - DIRT_DEPTH {
                vec![
                    r.get_id("nortech:dirt").unwrap(),
                    r.get_id("nortech:grass").unwrap(),
                ]
            } else if generator.ore_y.contains(&y) {
                vec![
                    r.get_id("nortech:stone").unwrap(),
                    r.get_id("nortech:iron_ore").unwrap(),
                    r.get_id("nortech:coal_ore").unwrap(),
                ]
            } else {
                vec![r.get_id("nortech:stone").unwrap()]
            };
            assert!(expected.contains(&chunk.get(p)));
        }
    }
}

#[test]
fn iron_ore_spawns_in_underground_chunks() {
    let mut generator = NoiseGen::new(7);
    let r = registry();
    let iron_ore = r.get_id("nortech:iron_ore").unwrap();
    // y in -48..-32: below any surface, and overlapping the ore band.
    let found = (-2..2).any(|x| {
        (-2..2).any(|z| {
            let chunk = generator.generate_chunk(ChunkPos::new(x, -3, z), &r);
            LocalPos::all().any(|p| chunk.get(p) == iron_ore)
        })
    });
    assert!(found, "no iron ore in 16 underground chunks");
}

fn area(y: Range<i32>) -> impl Iterator<Item = BlockPos> {
    (-32..32).flat_map(move |x| {
        let y = y.clone();
        (-32..32)
            .flat_map(move |z| y.clone().map(move |y| BlockPos::new(x, y, z)))
    })
}

fn density(ore: &Ore) -> f64 {
    let positions: Vec<_> = area(ore.config.y.clone()).collect();
    let found = positions.iter().filter(|p| ore.at(**p)).count();
    found as f64 / positions.len() as f64
}

#[test]
fn default_ores_are_rare_but_present() {
    let generator = NoiseGen::new(7);
    for ore in &generator.ores {
        let d = density(ore);
        let name = &ore.config.block;
        assert!(d > 0.001, "{name}: {:.2}% is ore", d * 100.0);
        assert!(d < 0.15, "{name}: {:.2}% is ore", d * 100.0);
    }
}

fn everywhere(block: &str, replaces: &str, y: Range<i32>) -> OreConfig {
    OreConfig {
        block: block.into(),
        replaces: replaces.into(),
        y,
        scale: 1.0 / 5.0,
        threshold: -2.0,
    }
}

fn deep_blocks(generator: &mut NoiseGen) -> Vec<(BlockPos, BlockId)> {
    let r = registry();
    (-4..0)
        .flat_map(|cy| {
            let pos = ChunkPos::new(0, cy, 0);
            let chunk = generator.generate_chunk(pos, &r);
            LocalPos::all()
                .map(move |p| (pos + p, chunk.get(p)))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn ores_stay_in_their_y_range() {
    let r = registry();
    let iron = r.get_id("nortech:iron_ore").unwrap();
    let config = Config {
        ores: vec![everywhere("nortech:iron_ore", "nortech:stone", -40..-30)],
        ..Config::default()
    };
    let mut generator = NoiseGen::with_config(7, config);

    for (pos, block) in deep_blocks(&mut generator) {
        let below_surface =
            pos.y() <= generator.surface_height(pos.x(), pos.z()) - DIRT_DEPTH;
        let expected = below_surface && (-40..-30).contains(&pos.y());
        assert_eq!(block == iron, expected, "at {pos:?}");
    }
}

#[test]
fn first_ore_in_the_list_wins() {
    let r = registry();
    let (iron, coal) = (
        r.get_id("nortech:iron_ore").unwrap(),
        r.get_id("nortech:coal_ore").unwrap(),
    );
    let config = Config {
        ores: vec![
            everywhere("nortech:coal_ore", "nortech:stone", -40..-30),
            everywhere("nortech:iron_ore", "nortech:stone", -40..-30),
        ],
        ..Config::default()
    };
    let blocks = deep_blocks(&mut NoiseGen::with_config(7, config));

    assert!(blocks.iter().any(|(_, b)| *b == coal));
    assert!(blocks.iter().all(|(_, b)| *b != iron));
}

#[test]
fn ores_only_replace_their_block() {
    let r = registry();
    let iron = r.get_id("nortech:iron_ore").unwrap();
    let config = Config {
        ores: vec![everywhere("nortech:iron_ore", "nortech:dirt", -64..64)],
        ..Config::default()
    };
    let blocks = deep_blocks(&mut NoiseGen::with_config(7, config));

    assert!(blocks.iter().all(|(_, b)| *b != iron));
}

#[test]
fn no_ores_is_all_stone_underground() {
    let r = registry();
    let stone = r.get_id("nortech:stone").unwrap();
    let mut generator =
        NoiseGen::with_config(7, Config { ores: vec![], ..Config::default() });
    let chunk = generator.generate_chunk(ChunkPos::new(0, -3, 0), &r);

    assert!(LocalPos::all().all(|p| chunk.get(p) == stone));
}

#[test]
fn ores_have_independent_noise() {
    let ore = |block: &str| OreConfig {
        block: block.into(),
        replaces: "nortech:stone".into(),
        y: -40..-10,
        scale: 1.0 / 5.0,
        threshold: 0.3,
    };
    let generator = NoiseGen::with_config(
        7,
        Config {
            ores: vec![ore("nortech:iron_ore"), ore("nortech:coal_ore")],
            ..Config::default()
        },
    );
    let [a, b] = &generator.ores[..] else { unreachable!() };

    let positions: Vec<_> = area(-40..-10).collect();
    let both = positions.iter().filter(|p| a.at(**p) && b.at(**p)).count();
    let overlap = both as f64 / positions.len() as f64;
    let expected = density(a) * density(b);
    assert!(
        overlap < 3.0 * expected,
        "overlap {:.3}%, expected about {:.3}%",
        overlap * 100.0,
        expected * 100.0
    );
}

#[test]
fn adding_an_ore_does_not_move_the_others() {
    let iron = || OreConfig {
        block: "nortech:iron_ore".into(),
        replaces: "nortech:stone".into(),
        y: -40..-10,
        scale: 1.0 / 5.0,
        threshold: 0.6,
    };
    let alone = NoiseGen::with_config(
        7,
        Config { ores: vec![iron()], ..Config::default() },
    );
    let mut config = Config::default();
    config
        .ores
        .insert(0, everywhere("nortech:coal_ore", "nortech:stone", 0..0));
    config.ores.push(iron());
    let crowded = NoiseGen::with_config(7, config);
    let (a, b) = (&alone.ores[0], crowded.ores.last().unwrap());

    assert!(area(-40..-10).all(|p| a.at(p) == b.at(p)));
}

#[test]
fn name_hash_is_stable() {
    assert_eq!(name_hash(""), 0x811c_9dc5);
    assert_eq!(name_hash("a"), 0xe40c_292c);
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
    let log = r.get_id("nortech:log").unwrap();
    let leaves = r.get_id("nortech:leaves").unwrap();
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
    let grass = r.get_id("nortech:grass").unwrap();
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

#[test]
fn every_block_comes_from_the_config() {
    let r = registry();
    let id = |name: &str| r.get_id(name).unwrap();
    let config = Config {
        filler: "nortech:plank".into(),
        surface_main: "nortech:iron_ore".into(),
        surface_detail: "nortech:coal_ore".into(),
        tree_log: "nortech:stone".into(),
        tree_leaves: "nortech:dirt".into(),
        ores: vec![],
    };
    let mut generator = NoiseGen::with_config(7, config);

    let mut found = HashMap::new();
    for x in -2..2 {
        for z in -2..2 {
            for y in -2..=2 {
                let pos = ChunkPos::new(x, y, z);
                let chunk = generator.generate_chunk(pos, &r);
                for p in LocalPos::all() {
                    *found.entry(chunk.get(p)).or_insert(0) += 1;
                }
            }
        }
    }

    for name in ["nortech:grass", "nortech:log", "nortech:leaves"] {
        assert!(!found.contains_key(&id(name)), "{name} was placed");
    }
    for name in [
        "nortech:plank",
        "nortech:iron_ore",
        "nortech:coal_ore",
        "nortech:stone",
        "nortech:dirt",
    ] {
        assert!(found.contains_key(&id(name)), "{name} was never placed");
    }
}
