use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    sync::mpsc::Receiver,
    thread,
    time::{Duration, Instant},
};

use glam::Vec3;
use nortech_core::{
    BlockId, BlockPos, CHUNK_SIZE, ChunkPos, TICK_PER_SECOND,
    entities::{BlockCtx, WorldCmd},
    items::{ItemStack, dropped::DroppedItem},
    menu::MenuId,
    player::{PLAYER_EYE_HEIGHT, PlayerId},
    protocol::{BlockChangedMsg, ClientMsg, ServerMsg, transport::Connection},
    registry::{Registries, entities::BlockEntityTypeRegistry},
};

use crate::{
    clients::{ClientId, ClientState, PlayerState},
    menus::OpenMenu,
    registry::get_linked_registries,
    world::ServerWorld,
    world_gen::{WorldGen, noise_gen::NoiseGen},
};

mod clients;
mod dropped_items;
mod handlers;
mod inventory;
mod menus;
mod outbox;
pub mod registry;
mod streaming;
mod world;
pub mod world_gen;

#[cfg(test)]
mod test;

pub const MAX_WORLD_CMD_PER_TICK: u32 = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Client(ClientId),
    All,
    HasChunk(ChunkPos),
    /// Every client that has the chunk, except one (usually the one that
    /// caused the message, which gets its own answer).
    HasChunkExcept(ChunkPos, ClientId),
    AllExcept(ClientId),
}

pub struct Server {
    // World
    pub(crate) world: ServerWorld,
    generator: Box<dyn WorldGen>,
    /// Set when the chunks players want changed outside of streaming (a
    /// client left), so the loaded chunks must be recomputed.
    wanted_chunks_changed: bool,

    registries: Registries,
    // Keeping entity registry separate, as only the server needs to know about
    // it
    entities: BlockEntityTypeRegistry,

    // Clients
    clients: BTreeMap<ClientId, ClientState>,
    connections: BTreeMap<ClientId, Box<dyn Connection<ServerMsg, ClientMsg>>>,
    next_client_id: u32,

    // Outbox (to send via connections)
    outbox: Vec<(Target, ServerMsg)>,

    // Players
    players: BTreeMap<PlayerId, PlayerState>,
    next_player_id: u32,

    player_menus: HashMap<PlayerId, HashSet<MenuId>>,
    menus_by_pos: HashMap<BlockPos, HashSet<MenuId>>,

    menus: HashMap<MenuId, OpenMenu>,
    /// Never reused, so a late message about a closed menu can't be taken
    /// for one about a newer menu.
    next_menu_id: MenuId,

    // world cmds
    cmds: Vec<WorldCmd>,

    // Config
    max_player_reach: f32,
    player_chunk_load_count: u32,
    chunks_per_tick: u32,
    allow_collision_placing: bool,
}

impl Server {
    pub fn new<T: WorldGen + 'static>(generator: T) -> Self {
        let (registries, entities) = get_linked_registries(
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/registries/blocks.ron"
            )),
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/registries/items.ron"
            )),
            PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/assets/registries/recipes.ron"
            )),
        )
        .unwrap();

        let mut this = Self {
            world: ServerWorld::empty(),
            generator: Box::new(generator),
            wanted_chunks_changed: false,

            registries,
            entities,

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
            allow_collision_placing: false,

            player_menus: HashMap::new(),
            menus_by_pos: HashMap::new(),
            menus: HashMap::new(),
            next_menu_id: MenuId(0),
            cmds: Vec::new(),
        };

        let greeter = this.registries.blocks.get_id("furnace").unwrap();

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
            &this.entities,
            &this.registries,
            &mut this.cmds,
        );

        this
    }

    pub fn spawn_position(&self) -> Vec3 {
        let surface = self.generator.surface_height(0, 0);
        Vec3::new(0.5, surface as f32 + 1.0 + PLAYER_EYE_HEIGHT, 0.5)
    }

    pub fn tick_entities(&mut self) {
        let (world, entities) = self.world.current_entities_and_world();
        entities.for_each(|(pos, entity)| {
            entity.tick(&mut BlockCtx::new(
                pos,
                world,
                &self.registries,
                &mut self.cmds,
            ));
        });
        self.update_menus();
    }

    pub fn drain_world_commands(&mut self) {
        for _ in 0..MAX_WORLD_CMD_PER_TICK {
            let Some(cmd) = self.cmds.try_remove(0) else { return };
            self.apply_world_cmd(cmd);
        }
    }

    pub fn apply_world_cmd(&mut self, cmd: WorldCmd) {
        match cmd {
            WorldCmd::BreakBlock { pos } => {
                self.apply_break_block_cmd(pos);
            }
            WorldCmd::PlaceBlock { block, pos } => {
                self.apply_place_block_cmd(block, pos);
            }
            WorldCmd::Drop { item, pos, velocity } => {
                self.apply_drop_block_cmd(item, pos, velocity);
            }
        }
    }

    fn apply_place_block_cmd(&mut self, block: BlockId, pos: BlockPos) {
        if self.world.get_block(pos) != Some(BlockId::AIR) {
            return;
        }
        if self.set_block(pos, block) {
            self.send(
                Target::HasChunk(pos.chunk()),
                BlockChangedMsg { pos, block },
            );
        }
    }

    fn apply_break_block_cmd(&mut self, pos: BlockPos) {
        if self.world.get_block_or_air(pos) == BlockId::AIR {
            return;
        }
        if self.set_block(pos, BlockId::AIR) {
            self.send(
                Target::HasChunk(pos.chunk()),
                BlockChangedMsg { pos, block: BlockId::AIR },
            );
        }
    }

    fn apply_drop_block_cmd(
        &mut self,
        item: ItemStack,
        pos: Vec3,
        velocity: Vec3,
    ) {
        self.world.add_dropped_item(DroppedItem::new(item, pos, velocity));
    }

    pub fn tick(&mut self) {
        self.handle_messages();
        self.load_and_unload_chunks_around_players();
        self.tick_entities();
        self.tick_dropped_items();
        self.drain_world_commands();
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
