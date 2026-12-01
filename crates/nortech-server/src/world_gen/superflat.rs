use std::array;

use nortech_core::{
    BlockId, CHUNK_SIZE, Chunk, ChunkPos, registry::blocks::BlockRegistry,
};

use crate::world_gen::WorldGen;

pub struct Superflat {
    slice: [Option<String>; CHUNK_SIZE as usize],
}

impl Default for Superflat {
    fn default() -> Self {
        Self::empty().stack(Some("dirt"), 7).stack(Some("grass"), 1)
    }
}

impl Superflat {
    pub fn empty() -> Self {
        Self { slice: array::from_fn(|_| None) }
    }

    pub fn set(
        &mut self,
        block: Option<impl Into<String>>,
        height: usize,
    ) -> bool {
        if height >= CHUNK_SIZE as usize {
            return false;
        }
        self.slice[height] = block.map(Into::into);
        true
    }

    #[must_use]
    pub fn stack(
        mut self,
        block: Option<impl Into<String> + Clone>,
        count: usize,
    ) -> Self {
        let start =
            self.slice.iter().rposition(Option::is_some).map_or(0, |y| y + 1);
        let end = (start + count).min(CHUNK_SIZE as usize);
        for i in start..end {
            self.set(block.clone(), i);
        }
        self
    }
}

impl WorldGen for Superflat {
    fn generate_chunk(
        &mut self,
        pos: ChunkPos,
        registry: &BlockRegistry,
    ) -> Chunk {
        if pos.y() != 0 {
            Chunk::empty()
        } else {
            Chunk::from_function(|local| {
                self.slice[local.y() as usize]
                    .as_ref()
                    .map_or(BlockId::AIR, |name| {
                        registry.registry().get_id(name).unwrap()
                    })
            })
        }
    }

    fn surface_height(&self, _x: i32, _z: i32) -> i32 {
        self.slice.iter().rposition(Option::is_some).map_or(-1, |y| y as i32)
    }
}

#[cfg(test)]
mod test {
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
}
