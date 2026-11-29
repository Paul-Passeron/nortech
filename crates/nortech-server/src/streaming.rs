use std::collections::HashSet;

use nortech_core::{
    BlockPos, CHUNK_SIZE, ChunkPos,
    player::PlayerId,
    protocol::{ChunkDataMsg, ChunkUnloadMsg},
};

use crate::{Server, Target};

impl Server {
    pub fn get_generated_chunks_around_player(
        &mut self,
        player: PlayerId,
        load: bool,
    ) -> Vec<ChunkPos> {
        let position = self.player_state(player).pos.floor().as_ivec3();
        let position = BlockPos::new(position.x, position.y, position.z);
        let center = position.chunk();

        let mut cube_radius: i32 = 0;
        while usize::try_from(2 * cube_radius + 1).unwrap().pow(3)
            < self.player_chunk_load_count as usize
        {
            cube_radius += 1;
        }
        let search_radius =
            3.0_f32.sqrt().mul_add(cube_radius as f32 + 0.5, 0.5).ceil() as i32;

        let player = [
            2 * i64::from(position.x()) + 1,
            2 * i64::from(position.y()) + 1,
            2 * i64::from(position.z()) + 1,
        ];
        let squared_distance_to_player = |chunk: ChunkPos| {
            let origin = chunk.origin();
            let chunk_center = [
                2 * i64::from(origin.x()) + i64::from(CHUNK_SIZE),
                2 * i64::from(origin.y()) + i64::from(CHUNK_SIZE),
                2 * i64::from(origin.z()) + i64::from(CHUNK_SIZE),
            ];
            (0..3).map(|i| (chunk_center[i] - player[i]).pow(2)).sum::<i64>()
        };

        let mut candidates = Vec::new();
        for dx in -search_radius..=search_radius {
            for dy in -search_radius..=search_radius {
                for dz in -search_radius..=search_radius {
                    candidates.push(ChunkPos::new(
                        center.x() + dx,
                        center.y() + dy,
                        center.z() + dz,
                    ));
                }
            }
        }

        candidates.sort_by_key(|&chunk| squared_distance_to_player(chunk));
        let it =
            candidates.into_iter().take(self.player_chunk_load_count as usize);
        if load {
            for p in it.clone() {
                if !self.world.load_chunk(p) {
                    let c = self.generator.generate_chunk(p, &self.registry);
                    self.world.add_chunk_unchecked(p, c);
                }
            }
        }
        it.collect()
    }

    pub fn send_chunks_around_player(&mut self, player: PlayerId) {
        let client = self.client_of_player(player);
        let chunks = self.get_generated_chunks_around_player(player, true);

        let wanted: HashSet<ChunkPos> = chunks.iter().copied().collect();
        let to_unload: Vec<ChunkPos> = self
            .client_state(client)
            .sent_chunks
            .difference(&wanted)
            .copied()
            .collect();
        for pos in to_unload {
            self.send(Target::Client(client), ChunkUnloadMsg { pos });
            self.clients.get_mut(&client).unwrap().sent_chunks.remove(&pos);
        }

        let player_chunks = self.client_state(client).sent_chunks.clone();
        let mut count = 0;
        for pos in chunks {
            if player_chunks.contains(&pos) {
                continue;
            }
            let Some(chunk) = self.world.store().get(pos) else {
                continue;
            };
            if count < self.chunks_per_tick {
                count += 1;
                self.send(
                    Target::Client(client),
                    ChunkDataMsg { pos, chunk: chunk.clone() },
                );
                self.clients.get_mut(&client).unwrap().sent_chunks.insert(pos);
            }
        }
    }

    pub fn load_and_unload_chunks_around_players(&mut self) {
        let mut wanted = HashSet::new();
        for player in self.players().collect::<Vec<_>>() {
            for c in self.get_generated_chunks_around_player(player, false) {
                wanted.insert(c);
            }
        }
        let loaded_chunks: HashSet<_> =
            self.world.chunks().map(|(p, _)| p).collect();
        for chunk in loaded_chunks.difference(&wanted) {
            self.world.unload_chunk(*chunk);
        }
        for chunk in wanted {
            if !self.world.load_chunk(chunk) {
                let generated =
                    self.generator.generate_chunk(chunk, &self.registry);
                self.world.add_chunk_unchecked(chunk, generated);
            }
        }
        for player in self.players().collect::<Vec<_>>() {
            self.send_chunks_around_player(player);
        }
    }
}
