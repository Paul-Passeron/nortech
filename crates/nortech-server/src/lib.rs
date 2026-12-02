use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::mpsc::Receiver,
    thread,
    time::{Duration, Instant},
};

use glam::Vec3;
use nortech_core::{
    BlockPos, CHUNK_SIZE, ChunkPos, TICK_PER_SECOND,
    player::{PLAYER_EYE_HEIGHT, PlayerId},
    protocol::{ClientMsg, ServerMsg, transport::Connection},
    registry::Registries,
};

use crate::{
    clients::{ClientId, ClientState, PlayerState},
    registry::{plain_registry_from_ron_file, registry_from_ron_file},
    world::ServerWorld,
    world_gen::{WorldGen, noise_gen::NoiseGen},
};

mod clients;
mod handlers;
mod inventory;
mod outbox;
pub mod registry;
mod streaming;
mod world;
pub mod world_gen;

#[cfg(test)]
mod test;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Client(ClientId),
    All,
    HasChunk(ChunkPos),
    /// Every client that has the chunk, except one (usually the one that
    /// caused the message, which gets its own answer).
    HasChunkExcept(ChunkPos, ClientId),
}

pub struct Server {
    // World
    world: ServerWorld,
    generator: Box<dyn WorldGen>,
    /// Set when the chunks players want changed outside of streaming (a
    /// client left), so the loaded chunks must be recomputed.
    wanted_chunks_changed: bool,

    registries: Registries,

    // Clients
    clients: BTreeMap<ClientId, ClientState>,
    connections: BTreeMap<ClientId, Box<dyn Connection<ServerMsg, ClientMsg>>>,
    next_client_id: u32,

    // Outbox (to send via connections)
    outbox: Vec<(Target, ServerMsg)>,

    // Players
    players: BTreeMap<PlayerId, PlayerState>,
    next_player_id: u32,

    // Config
    max_player_reach: f32,
    player_chunk_load_count: u32,
    chunks_per_tick: u32,
}

impl Server {
    pub fn new<T: WorldGen + 'static>(generator: T) -> Self {
        let blocks = registry_from_ron_file(PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/registries/blocks.ron"
        )))
        .unwrap();
        let items = plain_registry_from_ron_file(PathBuf::from(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/registries/items.ron"
        )))
        .unwrap();
        let mut this = Self {
            world: ServerWorld::empty(),
            generator: Box::new(generator),
            wanted_chunks_changed: false,

            registries: Registries { blocks, items },

            clients: BTreeMap::new(),
            next_client_id: 0,
            connections: BTreeMap::new(),
            outbox: Vec::new(),
            players: BTreeMap::new(),
            next_player_id: 0,
            player_chunk_load_count: 1024,
            chunks_per_tick: 256,
            // Slightly higher than in the client as the server
            // calculates from the center of the block.
            max_player_reach: 6.0,
        };

        let greeter =
            this.registries.blocks.registry().get_id("greeter").unwrap();

        let pos = ChunkPos::new(0, 0, 0);
        let chunk = this.generator.generate_chunk(pos, &this.registries.blocks);
        this.add_chunk_unchecked(pos, chunk);

        let height = this.generator.surface_height(1, 1);
        let height = if height % CHUNK_SIZE == CHUNK_SIZE - 1 {
            height
        } else {
            height + 1
        };
        this.world.set_block(
            BlockPos::new(1, height, 1),
            greeter,
            &this.registries.blocks,
        );

        this
    }

    pub fn spawn_position(&self) -> Vec3 {
        let surface = self.generator.surface_height(0, 0);
        Vec3::new(0.5, surface as f32 + 1.0 + PLAYER_EYE_HEIGHT, 0.5)
    }

    pub fn tick_entities(&mut self) {
        self.world
            .block_entities
            .iter_mut()
            .filter(|(pos, _)| self.world.world.is_loaded(**pos))
            .flat_map(|(bpos, entities)| {
                entities.iter_mut().map(|(pos, entity)| (*bpos + *pos, entity))
            })
            .for_each(|(pos, entity)| entity.tick(pos));
    }

    pub fn tick(&mut self) {
        self.handle_messages();
        self.load_and_unload_chunks_around_players();
        self.tick_entities();
        self.drain_outbox();
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new(NoiseGen::new(0xdead_beef))
    }
}

pub const TICK: Duration = Duration::from_millis(1000 / TICK_PER_SECOND as u64);
const MAX_BEHIND: Duration = Duration::from_millis(250);

pub fn run_server(
    mut server: Server,
    new_clients: Receiver<Box<dyn Connection<ServerMsg, ClientMsg>>>,
) -> Server {
    let mut next_tick = Instant::now();
    let mut tick: u64 = 0;
    loop {
        let start = Instant::now();
        while let Ok(conn) = new_clients.try_recv() {
            let id = server.register_boxed_client(conn);
            eprintln!("[server] client {id:?} connected");
        }

        server.tick();
        tick += 1;

        let took = start.elapsed();
        if took > TICK {
            eprintln!("[server] tick {tick} took {took:?} (budget = {TICK:?})");
        }

        next_tick += TICK;
        let now = Instant::now();
        if now > next_tick + MAX_BEHIND {
            next_tick = now;
        } else if next_tick > now {
            thread::sleep(next_tick - now);
        }
    }
}
