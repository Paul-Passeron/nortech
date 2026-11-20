use bevy::prelude as b;
use nortech_core::{BlockId, Chunk, ChunkPos, World};

#[derive(b::Resource)]
pub struct WorldRes(pub World);

fn get_default_world() -> World {
    let mut w = World::empty();
    let chunk = Chunk::from_function(|pos| {
        let y = pos.y();
        if y < 5 {
            BlockId::STONE
        } else if y < 7 {
            if (pos.x() + pos.z()) % 2 == 0 {
                BlockId::STONE
            } else {
                BlockId::DIRT
            }
        } else {
            BlockId::AIR
        }
    });
    w.add_chunk_unchecked(ChunkPos::new(0, 0, 0), chunk);
    w
}

pub fn get_default_world_res() -> WorldRes {
    WorldRes(get_default_world())
}
