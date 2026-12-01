use glam::{BVec3, Vec3, vec3};

use super::*;
use crate::{
    BlockId, Chunk, ChunkPos, World, aabb::Aabb,
    registry::blocks::BlockRegistry,
};

fn world(solid: impl Fn(i32, i32, i32) -> bool) -> World {
    let registry = BlockRegistry::default();
    let stone = registry.registry().get_id("stone").unwrap();

    let mut world = World::empty();
    for cx in -2..2 {
        for cy in -2..2 {
            for cz in -2..2 {
                let chunk_pos = ChunkPos::new(cx, cy, cz);
                let chunk = Chunk::from_function(|local| {
                    let p = chunk_pos + local;
                    if solid(p.x(), p.y(), p.z()) {
                        stone
                    } else {
                        BlockId::AIR
                    }
                });
                world.add_chunk_unchecked(chunk_pos, chunk);
            }
        }
    }
    world
}

/// Solid ground: everything below y = 0.
fn flat() -> World {
    world(|_, y, _| y < 0)
}

fn player_at_feet(feet: Vec3) -> Aabb {
    PLAYER_AABB + feet
}

fn assert_close(a: Vec3, b: Vec3) {
    assert!(a.abs_diff_eq(b, 1e-4), "{a} != {b}");
}

#[test]
fn falling_lands_exactly_on_the_floor() {
    let registry = BlockRegistry::default();
    let w = flat();
    let start = player_at_feet(vec3(0.5, 0.3, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(0.0, -1.0, 0.0));
    assert_close(end.min, vec3(0.2, 0.0, 0.2));
    assert_eq!(hit, BVec3::new(false, true, false));
}

#[test]
fn standing_on_the_floor_still_collides() {
    let registry = BlockRegistry::default();
    let w = flat();
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(0.0, -0.1, 0.0));
    assert_close(end.min, start.min);
    assert!(hit.y);
}

#[test]
fn walking_on_the_floor_does_not_collide() {
    let registry = BlockRegistry::default();
    let w = flat();
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(2.0, 0.0, 0.0));
    assert_close(end.min, start.min + vec3(2.0, 0.0, 0.0));
    assert_eq!(hit, BVec3::FALSE);
}

#[test]
fn jumping_into_a_ceiling_stops_the_head_under_it() {
    // Ceiling at y = 3 (the block from 3 to 4).
    let registry = BlockRegistry::default();
    let w = world(|_, y, _| y < 0 || y == 3);
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(0.0, 2.0, 0.0));
    assert_close(end.max.y * Vec3::Y, 3.0 * Vec3::Y);
    assert!(hit.y);
}

#[test]
fn walking_into_a_wall_stops_at_the_wall() {
    // Wall at x = 3.
    let registry = BlockRegistry::default();
    let w = world(|x, y, _| y < 0 || x == 3);
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(5.0, 0.0, 0.0));
    assert!((end.max.x - 3.0).abs() < 1e-4, "{}", end.max.x);
    assert_eq!(hit, BVec3::new(true, false, false));
}

#[test]
fn walking_diagonally_into_a_wall_slides_along_it() {
    let registry = BlockRegistry::default();
    let w = world(|x, y, _| y < 0 || x == 3);
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(5.0, 0.0, 2.0));
    assert!((end.max.x - 3.0).abs() < 1e-4);
    assert!((end.min.z - (0.2 + 2.0)).abs() < 1e-4);
    assert_eq!(hit, BVec3::new(true, false, false));
}

#[test]
fn fits_through_a_one_by_two_gap() {
    // Wall at x = 3 with a 1-wide, 2-tall hole at z = 0, y = 0..2.
    let registry = BlockRegistry::default();
    let w =
        world(|x, y, z| y < 0 || (x == 3 && !(z == 0 && (0..2).contains(&y))));
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(5.0, 0.0, 0.0));
    assert_close(end.min, start.min + vec3(5.0, 0.0, 0.0));
    assert_eq!(hit, BVec3::FALSE);
}

#[test]
fn does_not_fit_under_a_low_ceiling() {
    // Same hole, but only 1 block tall.
    let registry = BlockRegistry::default();
    let w = world(|x, y, z| y < 0 || (x == 3 && !(z == 0 && y == 0)));
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (_, hit) = move_and_collide(&w, &registry, start, vec3(5.0, 0.0, 0.0));
    assert!(hit.x);
}

#[test]
fn falling_fast_does_not_tunnel_through_a_thin_floor() {
    // A 1-block-thick floor at y = -10, nothing else.
    let registry = BlockRegistry::default();
    let w = world(|_, y, _| y == -10);
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(0.0, -20.0, 0.0));
    assert!((end.min.y - -9.0).abs() < 1e-4, "{}", end.min.y);
    assert!(hit.y);
}

#[test]
fn unloaded_chunks_are_solid() {
    // No chunks at all.
    let registry = BlockRegistry::default();
    let w = World::empty();
    let start = player_at_feet(vec3(0.5, 0.5, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(0.0, -1.0, 0.0));
    assert_close(end.min, vec3(0.2, 0.0, 0.2));
    assert!(hit.y);
}

#[test]
fn can_move_out_of_a_block_it_is_stuck_in() {
    // A block placed where the player's legs are.
    let registry = BlockRegistry::default();
    let w = world(|x, y, z| y < 0 || (x, y, z) == (0, 0, 0));
    let start = player_at_feet(vec3(0.5, 0.0, 0.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(1.0, 0.0, 0.0));
    assert_close(end.min, start.min + vec3(1.0, 0.0, 0.0));
    assert_eq!(hit, BVec3::FALSE);
}

#[test]
fn negative_coordinates_work() {
    let registry = BlockRegistry::default();
    let w = world(|x, y, _| y < -5 || x == -8);
    let start = player_at_feet(vec3(-3.5, -5.0, -3.5));
    let (end, hit) =
        move_and_collide(&w, &registry, start, vec3(-10.0, -1.0, 0.0));
    assert!((end.min.x - -7.0).abs() < 1e-4, "{}", end.min.x);
    assert!((end.min.y - -5.0).abs() < 1e-4, "{}", end.min.y);
    assert_eq!(hit, BVec3::new(true, true, false));
}
