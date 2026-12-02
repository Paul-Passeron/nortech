use nortech_core::{
    BlockId, BlockPos, Chunk, ChunkPos, World, face::BlockFace,
    registry::blocks::BlockRegistry,
};

use super::*;
use crate::world::WorldRes;

/// One loaded chunk at the origin with a single stone block at `(5, 5, 5)`.
fn world_with_block() -> WorldRes {
    let registry = BlockRegistry::default();
    let stone = registry.registry().get_id("stone").unwrap();
    let target = BlockPos::new(5, 5, 5).local();
    let mut world = World::empty();
    world.add_chunk_unchecked(
        ChunkPos::new(0, 0, 0),
        Chunk::from_function(
            |p| {
                if p == target { stone } else { BlockId::AIR }
            },
        ),
    );
    WorldRes { world, chunks_to_mesh: Vec::new() }
}

#[test]
fn hits_block_straight_ahead() {
    let w = world_with_block();
    let hit = w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::X);
    assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
}

#[test]
fn hits_block_diagonally() {
    let w = world_with_block();
    let hit = w.raycast(Vec3::new(1.5, 1.5, 1.5), Vec3::ONE);
    assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
}

#[test]
fn hits_block_going_negative() {
    let w = world_with_block();
    let hit = w.raycast(Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y);
    assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
}

#[test]
fn misses_when_aiming_away() {
    let w = world_with_block();
    assert_eq!(w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::NEG_X), None);
}

#[test]
fn grazing_past_a_block_misses_it() {
    let w = world_with_block();
    // Passes just above the block's top face.
    let hit = w.raycast(Vec3::new(0.5, 6.01, 5.5), Vec3::X);
    assert_eq!(hit, None);
}

#[test]
fn reports_the_face_the_ray_entered_through() {
    let w = world_with_block();
    let cases = [
        (Vec3::new(0.5, 5.5, 5.5), Vec3::X, BlockFace::West),
        (Vec3::new(9.5, 5.5, 5.5), Vec3::NEG_X, BlockFace::East),
        (Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y, BlockFace::Top),
        (Vec3::new(5.5, 0.5, 5.5), Vec3::Y, BlockFace::Bottom),
        (Vec3::new(5.5, 5.5, 0.5), Vec3::Z, BlockFace::North),
        (Vec3::new(5.5, 5.5, 9.5), Vec3::NEG_Z, BlockFace::South),
    ];
    for (pos, dir, face) in cases {
        let hit = w.raycast(pos, dir);
        assert_eq!(
            hit,
            Some(RaycastHitInfo { block: BlockPos::new(5, 5, 5), face }),
            "{dir}"
        );
    }
}

#[test]
fn placing_on_the_hit_face_lands_where_the_ray_came_from() {
    let w = world_with_block();
    let info = w.raycast(Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y).unwrap();
    assert_eq!(info.block + info.face, BlockPos::new(5, 6, 5));
}

#[test]
fn zero_direction_returns_none() {
    let w = world_with_block();
    assert_eq!(w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::ZERO), None);
}
