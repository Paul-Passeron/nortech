use bevy::prelude as b;
use nortech_core::{BlockId, CHUNK_SIZE, Chunk, ChunkPos, World};

#[derive(b::Resource)]
pub struct WorldRes(pub World);

const fn get_chunk(pos: nortech_core::LocalPos, flip_x: bool, flip_z: bool) -> BlockId {
    let x = if flip_x {
        CHUNK_SIZE as u32 - pos.x()
    } else {
        pos.x()
    };
    let y = pos.y();
    let z = if flip_z {
        CHUNK_SIZE as u32 - pos.z()
    } else {
        pos.z()
    };
    if x > 6 {
        if y < 6 {
            BlockId::STONE
        } else if x >= y {
            if x % 2 == 0 {
                BlockId::STONE
            } else {
                BlockId::DIRT
            }
        } else {
            BlockId::AIR
        }
    } else {
        if y < 6 {
            BlockId::STONE
        } else if y < 7 {
            if (x + z) % 2 == 0 {
                BlockId::STONE
            } else {
                BlockId::DIRT
            }
        } else {
            BlockId::AIR
        }
    }
}

fn get_default_world() -> World {
    let mut w = World::empty();

    let chunk_poses = [
        ChunkPos::new(0, 0, 0),
        ChunkPos::new(1, 0, 0),
        ChunkPos::new(0, 0, 1),
        ChunkPos::new(1, 0, 1),
    ];

    let chunks = chunk_poses.iter().map(|cp| {
        (
            cp,
            Chunk::from_function(|pos| get_chunk(pos, cp.z() % 2 == 1, cp.x() % 2 == 0)),
        )
    });
    for chunk in chunks {
        w.add_chunk_unchecked(*chunk.0, chunk.1);
    }
    w
}

pub fn get_default_world_res() -> WorldRes {
    WorldRes(get_default_world())
}
