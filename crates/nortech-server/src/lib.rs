use std::{
    collections::{BTreeMap, HashSet},
    path::PathBuf,
    sync::mpsc::Receiver,
    thread,
    time::{Duration, Instant},
};

use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos, CHUNK_SIZE, ChunkPos, TICK_PER_SECOND, World,
    player::{PLAYER_EYE_HEIGHT, PlayerId},
    protocol::{
        BlockChangedMsg, ChunkDataMsg, ChunkUnloadMsg, ClientMsg, EditId,
        EditResultMsg, ServerMsg,
        transport::{Connection, Disconnected},
    },
    registry::BlockRegistry,
};

use crate::{
    clients::{ClientId, ClientPhase, ClientState},
    registry::registry_from_ron_file,
    world_gen::{WorldGen, noise_gen::NoiseGen},
};

pub mod clients;
pub mod handlers;
pub mod registry;
pub mod world_gen;

#[cfg(test)]
mod test;

pub struct PlayerState {
    pub name: String,
    pub client: ClientId,
    pub pos: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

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
    world: World,
    generator: Box<dyn WorldGen>,

    registry: BlockRegistry,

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
        Self {
            world: World::empty(),
            generator: Box::new(generator),

            registry: registry_from_ron_file(PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/block_registry.ron"
            )))
            .unwrap(),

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
        }
    }

    pub fn player_state(&self, player: PlayerId) -> &PlayerState {
        &self.players[&player]
    }

    pub fn client_state(&self, client: ClientId) -> &ClientState {
        &self.clients[&client]
    }

    pub fn client_of_player(&self, player: PlayerId) -> ClientId {
        self.player_state(player).client
    }

    pub fn player_of_client(&self, client: ClientId) -> Option<PlayerId> {
        self.client_state(client).phase.player()
    }

    pub fn add_player(&mut self, client: ClientId, name: String) -> PlayerId {
        let pos = self.spawn_position();
        let state = PlayerState { name, client, pos, yaw: 0.0, pitch: 0.0 };
        let player_id = PlayerId(self.next_player_id);
        self.next_player_id += 1;
        self.players.insert(player_id, state);
        player_id
    }

    pub fn spawn_position(&self) -> Vec3 {
        let surface = self.generator.surface_height(0, 0);
        Vec3::new(0.5, surface as f32 + 1.0 + PLAYER_EYE_HEIGHT, 0.5)
    }

    pub fn send(&mut self, target: Target, msg: impl Into<ServerMsg>) {
        self.outbox.push((target, msg.into()));
    }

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

    /// Finishes the edit `id` of `client` at `pos`: applies `new_block` if the
    /// edit was accepted and tells the other clients that have the chunk,
    /// then answers `client` with what is really at `pos`.
    fn finish_edit(
        &mut self,
        client: ClientId,
        id: EditId,
        pos: BlockPos,
        new_block: Option<BlockId>,
    ) {
        if let Some(block) = new_block {
            self.world.set_block(pos, block);
            self.send(
                Target::HasChunkExcept(pos.chunk(), client),
                BlockChangedMsg { pos, block },
            );
        }
        let block = self.world.get_block_or_air(pos);
        self.send(Target::Client(client), EditResultMsg { id, pos, block });
    }

    pub fn change_block(&mut self, pos: BlockPos, block: BlockId) {
        let chunk_pos = pos.chunk();
        let _ = self.world.set_block(pos, block);
        self.send(Target::HasChunk(chunk_pos), BlockChangedMsg { pos, block });
    }

    fn players(&self) -> Vec<PlayerId> {
        self.clients
            .keys()
            .copied()
            .filter_map(|client| self.player_of_client(client))
            .collect()
    }

    fn clients(&self) -> Vec<ClientId> {
        self.players().into_iter().map(|p| self.client_of_player(p)).collect()
    }

    fn send_msg(&mut self, target: Target, msg: ServerMsg) {
        match target {
            Target::Client(client) => self.send_to_client(msg, client),
            Target::All => {
                for client in self.clients() {
                    self.send_to_client(msg.clone(), client);
                }
            }
            Target::HasChunk(chunk_pos) => {
                let clients = self.clients_with_chunk(chunk_pos);
                for client in clients {
                    self.send_to_client(msg.clone(), client);
                }
            }
            Target::HasChunkExcept(chunk_pos, except) => {
                let clients = self.clients_with_chunk(chunk_pos);
                for client in clients.into_iter().filter(|&c| c != except) {
                    self.send_to_client(msg.clone(), client);
                }
            }
        }
    }

    fn clients_with_chunk(&self, chunk_pos: ChunkPos) -> Vec<ClientId> {
        self.players()
            .into_iter()
            .map(|p| self.client_of_player(p))
            .filter(|client| {
                self.client_state(*client).sent_chunks.contains(&chunk_pos)
            })
            .collect::<Vec<_>>()
    }

    fn send_to_client(&mut self, msg: ServerMsg, client_id: ClientId) {
        let result = self.connections.get_mut(&client_id).unwrap().send(msg);
        if result == Err(Disconnected) {
            // TODO: disconnect_client
        }
    }

    fn drain_outbox(&mut self) {
        let outbox = std::mem::take(&mut self.outbox);
        for (target, msg) in outbox {
            self.send_msg(target, msg);
        }
    }

    pub fn tick(&mut self) {
        self.handle_messages();
        self.load_and_unload_chunks_around_players();
        self.drain_outbox();
    }

    fn load_and_unload_chunks_around_players(&mut self) {
        let mut wanted = HashSet::new();
        for player in self.players() {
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
        for player in self.players() {
            self.send_chunks_around_player(player);
        }
    }

    pub fn client_count(&self) -> usize {
        self.clients
            .values()
            .filter(|state| state.phase != ClientPhase::Disconnected)
            .count()
    }
}

impl ClientPhase {
    pub const fn player(self) -> Option<PlayerId> {
        match self {
            Self::Disconnected | Self::Connecting => None,
            Self::Playing(player_id) => Some(player_id),
        }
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
