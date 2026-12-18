use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, mpsc::Receiver},
    thread,
    time::{Duration, Instant},
};

use glam::Vec3;
use itertools::Itertools;
use nortech_base::{DEFAULT_WORLD_GEN, Nortech};
use nortech_core::{
    BlockPos, ChunkPos, TICK_PER_SECOND,
    entities::{BlockCtx, WorldCmd},
    menu::MenuId,
    mods::{HookCtx, Mod},
    player::{PLAYER_EYE_HEIGHT, PlayerId},
    protocol::{ClientMsg, ServerMsg, transport::Connection},
    registrar::{Registrar, Regs},
    registry::{Registries, entities::BlockEntityTypeRegistry},
    world_gen::WorldGen,
};
#[cfg(feature = "dev")]
use nortech_util_mods::StartingInventory;
use nortech_util_mods::TickPerf;

use crate::{
    chunk_generator::ChunkGenerator,
    clients::{ClientId, ClientState, PlayerState},
    menus::OpenMenu,
    world::ServerWorld,
};

mod breaking;
mod chunk_generator;
mod clients;
mod dropped_items;
mod handlers;
mod inventory;
mod menus;
mod outbox;
mod streaming;
mod world;
mod world_cmd;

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
    generator: Arc<dyn WorldGen>,
    chunk_generator: ChunkGenerator,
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

    mods: Vec<Box<dyn Mod>>,
}

impl Server {
    pub fn new(
        mods: Vec<Box<dyn Mod>>,
        world_gen: &str,
        seed: u32,
    ) -> Result<Self, String> {
        let mut r = Registrar::new();

        for the_mod in &mods {
            the_mod.register(&mut r);
        }

        let Regs { registries, entities, world_gens } =
            r.link().map_err(|errs| {
                errs.iter().map(|err| format!("{err:?}")).join("\n")
            })?;
        let generator = world_gens
            .build(world_gen, seed, &registries)
            .ok_or_else(|| format!("unknown world generator `{world_gen}`"))?;

        let generator: Arc<dyn WorldGen> = Arc::from(generator);
        let chunk_generator =
            ChunkGenerator::new(generator.clone(), registries.blocks.clone());

        Ok(Self {
            world: ServerWorld::empty(),
            generator,
            chunk_generator,
            wanted_chunks_changed: false,

            registries,
            entities,

            clients: BTreeMap::new(),
            next_client_id: 0,
            connections: BTreeMap::new(),
            outbox: Vec::new(),
            players: BTreeMap::new(),
            next_player_id: 0,
            player_chunk_load_count: 4096,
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

            mods,
        })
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
            WorldCmd::Give { player, items } => {
                self.apply_give_cmd(player, items)
            }
        }
    }

    fn on_tick_begin_mods(&mut self) {
        let mut ctx =
            HookCtx::new(self.world.world(), &self.registries, &mut self.cmds);
        for the_mod in &mut self.mods {
            the_mod.on_tick_begin(&mut ctx);
        }
    }

    fn on_tick_end_mods(&mut self) {
        let mut ctx =
            HookCtx::new(self.world.world(), &self.registries, &mut self.cmds);
        for the_mod in &mut self.mods {
            the_mod.on_tick_end(&mut ctx);
        }
    }

    pub fn tick(&mut self) {
        self.on_tick_begin_mods();
        self.handle_messages();
        self.load_and_unload_chunks_around_players();
        self.tick_entities();
        self.tick_dropped_items();
        self.drain_world_commands();
        self.reset_breakings_on_tool_change();
        self.on_tick_end_mods();
        self.drain_outbox();
    }
}

impl Default for Server {
    fn default() -> Self {
        Self::new(mod_list(), DEFAULT_WORLD_GEN, 0xdead_beef).unwrap()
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

pub fn mod_list() -> Vec<Box<dyn Mod>> {
    vec![
        Box::new(Nortech),
        Box::new(TickPerf::default()),
        #[cfg(feature = "dev")]
        {
            Box::new(StartingInventory)
        },
    ]
}
