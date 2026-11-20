use nortech_core::{BlockId, Chunk, ChunkPos, World};

pub fn get_default_world() -> World {
    let mut w = World::empty();
    let chunk = Chunk::from_function(|pos| {
        let z = pos.z();
        if z < 5 {
            BlockId::STONE
        } else if z < 7 {
            BlockId::DIRT
        } else {
            BlockId::AIR
        }
    });
    w.add_chunk_unchecked(ChunkPos::new(0, 0, 0), chunk);
    w
}
