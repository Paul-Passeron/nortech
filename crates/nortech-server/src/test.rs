use std::{
    assert_matches,
    collections::HashSet,
    sync::{Mutex, mpsc::Sender},
    time::Duration,
};

use nortech_core::{
    BlockId, BlockPos, Chunk,
    entities::{BlockEntity, BlockEntityType},
    inventory::Inventory,
    items::{ItemMetadata, ItemStack, ItemType},
    menu::ClickButton,
    player::{HOTBAR_COUNT, INVENTORY_CAPACITY},
    protocol::{
        BlockChangedMsg, BreakBlockMsg, CloseMenuMsg, DropItemMsg,
        DroppedItemId, EditId, EditResultMsg, HelloMsg, InventoryClickMsg,
        MoveId, PlaceBlockMsg, PlayerMoveMsg, SelectSlotMsg, StartBreakingMsg,
        UseBlockMsg, transport::ConnectionError,
    },
    registry::blocks::{BlockDef, BlockRegistry},
};

use super::*;

pub struct DummyConnection;

impl Connection<ServerMsg, ClientMsg> for DummyConnection {
    fn send(&mut self, _msg: ServerMsg) -> Result<(), ConnectionError> {
        Ok(())
    }

    fn try_recv(&mut self) -> Result<Option<ClientMsg>, ConnectionError> {
        Ok(None)
    }
}

fn all_chunks_sent(s: &Server) -> bool {
    s.playing_clients().all(|client| {
        s.client_state(client)
            .wanted_chunks
            .as_ref()
            .is_some_and(|wanted| wanted.complete)
    })
}

fn tick_until(s: &mut Server, done: impl Fn(&Server) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(30);
    while !done(s) {
        assert!(Instant::now() < deadline, "timed out");
        s.tick();
        thread::sleep(Duration::from_millis(1));
    }
}

struct GatedGen(Mutex<Receiver<()>>);

impl WorldGen for GatedGen {
    fn generate_chunk(&self, _: ChunkPos, _: &BlockRegistry) -> Chunk {
        let _ = self.0.lock().unwrap().recv();
        Chunk::empty()
    }

    fn surface_height(&self, _x: i32, _z: i32) -> i32 {
        0
    }
}

fn gated_server(player_chunk_load_count: u32) -> (Server, Sender<()>) {
    let (gate, gate_rx) = std::sync::mpsc::channel();
    let s = Server::default();
    let chunk_generator = ChunkGenerator::new(
        Arc::new(GatedGen(Mutex::new(gate_rx))),
        s.registries.blocks.clone(),
    );
    (Server { chunk_generator, player_chunk_load_count, ..s }, gate)
}

#[test]
fn ticks_do_not_wait_for_world_gen() {
    let (mut s, gate) = gated_server(8);
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "A".into() }.into());

    for _ in 0..3 {
        s.tick();
    }
    assert!(s.client_state(c).sent_chunks.is_empty());

    gate.send(()).unwrap();
    tick_until(&mut s, |s| s.client_state(c).sent_chunks.len() == 1);

    drop(gate);
    tick_until(&mut s, all_chunks_sent);
    assert_eq!(s.client_state(c).sent_chunks.len(), 8);
}

#[test]
fn chunks_generated_after_the_player_left_stay_unloaded() {
    let (mut s, gate) = gated_server(8);
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "A".into() }.into());
    s.tick();
    let first = s.client_state(c).wanted_chunks.clone().unwrap().chunks;

    let far = PlayerMoveMsg {
        id: MoveId::default(),
        pos: Vec3::new(10_000.0, 0.0, 0.0),
        yaw: 0.0,
        pitch: 0.0,
    };
    s.handle(c, far.into());
    drop(gate);
    tick_until(&mut s, all_chunks_sent);

    for pos in first {
        assert!(s.world.store().contains(pos));
        assert!(!s.world.is_loaded(pos));
        assert!(!s.client_state(c).sent_chunks.contains(&pos));
    }
}

#[test]
fn hello_from_client() {
    let mut s = Server::default();
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "John Doe".into() }.into());
    assert_matches!(s.player_of_client(c), Some(PlayerId(_)));
    assert!(!s.outbox.is_empty());
}

#[test]
fn moving_away_unloads_sent_chunks() {
    let mut s = Server::default();
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "A".into() }.into());
    tick_until(&mut s, all_chunks_sent);
    let first: HashSet<ChunkPos> = s.client_state(c).sent_chunks.clone();
    assert!(!first.is_empty());

    let far = PlayerMoveMsg {
        id: MoveId::default(),
        pos: Vec3::new(10_000.0, 0.0, 0.0),
        yaw: 0.0,
        pitch: 0.0,
    };
    s.handle(c, far.into());
    s.load_and_unload_chunks_around_players();

    let unloaded: HashSet<ChunkPos> = s
        .outbox
        .iter()
        .filter_map(|(target, msg)| match (target, msg) {
            (Target::Client(to), ServerMsg::ChunkUnload(m)) if *to == c => {
                Some(m.pos)
            }
            _ => None,
        })
        .collect();
    assert_eq!(unloaded, first);
    assert!(s.client_state(c).sent_chunks.is_disjoint(&first));
}

#[test]
fn idle_player_gets_nothing_once_streamed() {
    let mut s = Server {
        player_chunk_load_count: 64,
        chunks_per_tick: 16,
        ..Server::default()
    };
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "A".into() }.into());

    tick_until(&mut s, all_chunks_sent);
    assert_eq!(s.client_state(c).sent_chunks.len(), 64);
    assert!(s.client_state(c).wanted_chunks.as_ref().unwrap().complete);

    s.load_and_unload_chunks_around_players();
    assert!(s.outbox.is_empty());
}

#[test]
fn player_spawns_on_top_of_terrain() {
    let mut s = Server::default();
    let c = s.register_client(DummyConnection);
    s.handle(c, HelloMsg { name: "A".into() }.into());
    tick_until(&mut s, all_chunks_sent);
    let pos = s.player_state(s.player_of_client(c).unwrap()).pos;

    let feet = (pos - Vec3::Y * PLAYER_EYE_HEIGHT).floor().as_ivec3();
    let feet = BlockPos::new(feet.x, feet.y, feet.z);
    let below = BlockPos::new(feet.x(), feet.y() - 1, feet.z());
    assert_eq!(s.world.get_block(feet), Some(BlockId::AIR));
    let ground = s.world.get_block(below);
    assert!(
        ground.is_some_and(|b| b != BlockId::AIR),
        "expected solid ground under spawn, got {ground:?}"
    );
}

/// Server with two players at spawn, chunks streamed. Returns the server,
/// both clients and the solid block under the spawn.
fn two_players() -> (Server, ClientId, ClientId, BlockPos) {
    let mut s = Server { allow_collision_placing: true, ..Default::default() };

    let a = s.register_client(DummyConnection);
    let b = s.register_client(DummyConnection);
    s.handle(a, HelloMsg { name: "A".into() }.into());
    s.handle(b, HelloMsg { name: "B".into() }.into());

    // Also applies the starting items mods give, emptied right after.
    tick_until(&mut s, all_chunks_sent);
    s.player_state_mut(s.player_of_client(a).unwrap()).inventory =
        Inventory::new(INVENTORY_CAPACITY as usize);
    s.player_state_mut(s.player_of_client(b).unwrap()).inventory =
        Inventory::new(INVENTORY_CAPACITY as usize);
    let pos = s.player_state(s.player_of_client(a).unwrap()).pos;
    let feet = (pos - Vec3::Y * PLAYER_EYE_HEIGHT).floor().as_ivec3();
    let ground = BlockPos::new(feet.x, feet.y - 1, feet.z);
    assert_ne!(s.world.get_block_or_air(ground), BlockId::AIR);
    (s, a, b, ground)
}

/// Starts breaking `pos` and pretends it was held for the block's hardness,
/// as a client does before sending `BreakBlock`.
fn hold_break(s: &mut Server, client: ClientId, pos: BlockPos) {
    s.handle(client, StartBreakingMsg { pos }.into());
    let hardness = s.hardness_at(pos).expect("block can be broken");
    let player = s.player_of_client(client).unwrap();
    s.player_state_mut(player)
        .breaking
        .as_mut()
        .expect("breaking started")
        .backdate(Duration::from_secs_f32(hardness));
}

#[test]
fn accepted_edit_answers_sender_and_tells_others() {
    let (mut s, a, _, ground) = two_players();
    let id = EditId(7);
    hold_break(&mut s, a, ground);
    s.handle(a, BreakBlockMsg { id, pos: ground }.into());

    assert_eq!(s.world.get_block_or_air(ground), BlockId::AIR);
    let answer = EditResultMsg { id, pos: ground, block: BlockId::AIR };
    assert!(s.outbox.iter().any(|(target, msg)| {
        *target == Target::Client(a)
            && matches!(msg, ServerMsg::EditResult(m) if *m == answer)
    }));
    let change = BlockChangedMsg { pos: ground, block: BlockId::AIR };
    assert!(s.outbox.iter().any(|(target, msg)| {
        *target == Target::HasChunkExcept(ground.chunk(), a)
            && matches!(msg, ServerMsg::BlockChanged(m) if *m == change)
    }));
}

#[test]
fn refused_edit_only_answers_sender() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:dirt", 1);
    s.outbox.clear();
    let before = s.world.get_block_or_air(ground);
    let id = EditId(3);
    // The ground isn't air, so placing there is refused.
    s.handle(a, PlaceBlockMsg { id, pos: ground, slot: 0 }.into());

    assert_eq!(s.world.get_block_or_air(ground), before);
    let answer = EditResultMsg { id, pos: ground, block: before };
    assert_eq!(s.outbox.len(), 1, "{:?}", s.outbox);
    let (target, msg) = &s.outbox[0];
    assert_eq!(*target, Target::Client(a));
    assert!(matches!(msg, ServerMsg::EditResult(m) if *m == answer));
}

/// Puts `count` of the item `name` in `slot` of `client`'s inventory.
fn give(s: &mut Server, client: ClientId, slot: usize, name: &str, count: u32) {
    let id = s.registries.items.get_id(name).unwrap();
    let stack = ItemStack {
        item: ItemType { id, metadata: ItemMetadata::default() },
        count: count.try_into().unwrap(),
    };
    let player = s.player_of_client(client).unwrap();
    let inventory = &mut s.players.get_mut(&player).unwrap().inventory;
    let leftover = inventory.insert(&s.registries.items, slot, stack).unwrap();
    assert_eq!(leftover.leftover, None);
}

fn slot_count(s: &Server, client: ClientId, slot: usize) -> Option<u32> {
    let player = s.player_of_client(client).unwrap();
    s.player_state(player).inventory.get(slot).map(|st| st.count().get())
}

/// The air block right above `ground`.
fn above(ground: BlockPos) -> BlockPos {
    BlockPos::new(ground.x(), ground.y() + 1, ground.z())
}

#[test]
fn placing_uses_the_slot_item_and_consumes_it() {
    let (mut s, a, _, ground) = two_players();
    let pos = above(ground);
    assert_eq!(s.world.get_block_or_air(pos), BlockId::AIR);
    give(&mut s, a, 2, "nortech:stone", 3);

    s.handle(a, PlaceBlockMsg { id: EditId(1), pos, slot: 2 }.into());

    let stone = s.registries.blocks.get_id("nortech:stone").unwrap();
    assert_eq!(s.world.get_block_or_air(pos), stone);
    assert_eq!(slot_count(&s, a, 2), Some(2));
}

#[test]
fn placing_last_item_empties_the_slot() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:dirt", 1);

    s.handle(
        a,
        PlaceBlockMsg { id: EditId(1), pos: above(ground), slot: 0 }.into(),
    );

    assert_ne!(s.world.get_block_or_air(above(ground)), BlockId::AIR);
    assert_eq!(slot_count(&s, a, 0), None);
}

#[test]
fn placing_from_empty_or_invalid_slot_is_refused() {
    let (mut s, a, _, ground) = two_players();
    let pos = above(ground);
    for slot in [0, 1000] {
        s.outbox.clear();
        s.handle(a, PlaceBlockMsg { id: EditId(1), pos, slot }.into());

        assert_eq!(s.world.get_block_or_air(pos), BlockId::AIR);
        let answer = EditResultMsg { id: EditId(1), pos, block: BlockId::AIR };
        assert_eq!(s.outbox.len(), 1, "{:?}", s.outbox);
        assert!(
            matches!(&s.outbox[0].1, ServerMsg::EditResult(m) if *m == answer)
        );
    }
}

#[test]
fn refused_placement_keeps_the_item() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:dirt", 5);

    // Ground isn't air: refused.
    s.handle(a, PlaceBlockMsg { id: EditId(1), pos: ground, slot: 0 }.into());

    assert_eq!(slot_count(&s, a, 0), Some(5));
}

fn held_count(s: &Server, client: ClientId) -> Option<u32> {
    let player = s.player_of_client(client).unwrap();
    s.player_state(player).held.as_ref().map(|st| st.count().get())
}

fn sent_to(
    s: &Server,
    client: ClientId,
    f: impl Fn(&ServerMsg) -> bool,
) -> bool {
    s.outbox
        .iter()
        .any(|(target, msg)| *target == Target::Client(client) && f(msg))
}

#[test]
fn inventory_click_moves_a_stack_without_a_menu() {
    let (mut s, a, _, _) = two_players();
    give(&mut s, a, 0, "nortech:dirt", 5);
    s.outbox.clear();

    let primary = ClickButton::Primary;
    s.handle(a, InventoryClickMsg { slot: 0, button: primary }.into());

    assert_eq!(slot_count(&s, a, 0), None);
    assert_eq!(held_count(&s, a), Some(5));
    assert!(sent_to(&s, a, |m| matches!(m, ServerMsg::HeldSync(_))));
    assert!(sent_to(&s, a, |m| matches!(m, ServerMsg::InventorySync(_))));

    s.handle(a, InventoryClickMsg { slot: 3, button: primary }.into());

    assert_eq!(slot_count(&s, a, 3), Some(5));
    assert_eq!(held_count(&s, a), None);
}

#[test]
fn inventory_click_on_invalid_slot_changes_nothing() {
    let (mut s, a, _, _) = two_players();
    give(&mut s, a, 0, "nortech:dirt", 5);
    s.outbox.clear();

    let slot = u16::try_from(INVENTORY_CAPACITY).unwrap();
    let click = InventoryClickMsg { slot, button: ClickButton::Primary };
    s.handle(a, click.into());

    assert_eq!(slot_count(&s, a, 0), Some(5));
    assert_eq!(held_count(&s, a), None);
    assert!(s.outbox.is_empty(), "{:?}", s.outbox);
}

#[test]
fn break_without_start_is_rejected_but_answered() {
    let (mut s, a, _, ground) = two_players();
    let before = s.world.get_block_or_air(ground);
    s.outbox.clear();
    let id = EditId(3);
    s.handle(a, BreakBlockMsg { id, pos: ground }.into());

    assert_eq!(s.world.get_block_or_air(ground), before);
    let answer = EditResultMsg { id, pos: ground, block: before };
    assert!(s.outbox.iter().any(|(target, msg)| {
        *target == Target::Client(a)
            && matches!(msg, ServerMsg::EditResult(m) if *m == answer)
    }));
}

#[test]
fn break_held_longer_than_hardness_is_accepted() {
    let (mut s, a, _, ground) = two_players();
    hold_break(&mut s, a, ground);
    let player = s.player_of_client(a).unwrap();
    s.player_state_mut(player)
        .breaking
        .as_mut()
        .unwrap()
        .backdate(Duration::from_secs(5));
    s.handle(a, BreakBlockMsg { id: EditId(4), pos: ground }.into());

    assert_eq!(s.world.get_block_or_air(ground), BlockId::AIR);
}

#[test]
fn break_of_another_block_than_started_is_rejected() {
    let (mut s, a, _, ground) = two_players();
    let other = BlockPos::new(ground.x(), ground.y() - 1, ground.z());
    let before = s.world.get_block_or_air(other);
    assert_ne!(before, BlockId::AIR);
    hold_break(&mut s, a, ground);
    s.handle(a, BreakBlockMsg { id: EditId(5), pos: other }.into());

    assert_eq!(s.world.get_block_or_air(other), before);
    assert_ne!(s.world.get_block_or_air(ground), BlockId::AIR);
}

fn is_broken(s: &Server, ground: BlockPos) -> bool {
    s.world.get_block_or_air(ground) == BlockId::AIR
}

#[test]
fn switching_from_hand_to_tool_resets_breaking() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 1, "nortech:wood_pickaxe", 1);
    hold_break(&mut s, a, ground);
    s.handle(a, SelectSlotMsg { slot: 1 }.into());
    s.handle(a, BreakBlockMsg { id: EditId(6), pos: ground }.into());

    assert!(!is_broken(&s, ground));
}

#[test]
fn switching_from_tool_to_plain_item_resets_breaking() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:wood_pickaxe", 1);
    give(&mut s, a, 1, "nortech:dirt", 1);
    hold_break(&mut s, a, ground);
    s.handle(a, SelectSlotMsg { slot: 1 }.into());
    s.handle(a, BreakBlockMsg { id: EditId(7), pos: ground }.into());

    assert!(!is_broken(&s, ground));
}

#[test]
fn switching_between_non_tools_keeps_breaking() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 1, "nortech:dirt", 1);
    hold_break(&mut s, a, ground);
    s.handle(a, SelectSlotMsg { slot: 1 }.into());
    s.handle(a, BreakBlockMsg { id: EditId(8), pos: ground }.into());

    assert!(is_broken(&s, ground));
}

#[test]
fn switching_between_tools_of_the_same_kind_drops_breaking() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:wood_pickaxe", 1);
    give(&mut s, a, 1, "nortech:iron_pickaxe", 1);
    hold_break(&mut s, a, ground);
    s.handle(a, SelectSlotMsg { slot: 1 }.into());
    s.handle(a, BreakBlockMsg { id: EditId(9), pos: ground }.into());

    assert!(!is_broken(&s, ground));
}

#[test]
fn dropping_the_held_tool_resets_breaking() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:wood_pickaxe", 1);
    hold_break(&mut s, a, ground);
    let amount = 1.try_into().unwrap();
    s.handle(a, DropItemMsg { slot: 0, amount }.into());
    s.tick();
    s.handle(a, BreakBlockMsg { id: EditId(10), pos: ground }.into());

    assert!(!is_broken(&s, ground));
}

#[test]
fn selecting_a_slot_outside_the_hotbar_is_ignored() {
    let (mut s, a, _, _) = two_players();
    s.handle(a, SelectSlotMsg { slot: HOTBAR_COUNT as usize }.into());

    let player = s.player_of_client(a).unwrap();
    assert_eq!(s.player_state(player).selected_slot, 0);
}

/// `two_players`, with a furnace next to the spawn that `a` opened.
fn furnace_open_by_a() -> (Server, ClientId, ClientId, BlockPos, MenuId) {
    let (mut s, a, b, ground) = two_players();
    let furnace = above(ground);
    let id = s.registries.blocks.get_id("nortech:furnace").unwrap();
    assert!(s.set_block(furnace, id, true));
    s.outbox.clear();

    s.handle(a, UseBlockMsg { pos: furnace }.into());
    let menu = s
        .outbox
        .iter()
        .find_map(|(target, msg)| match msg {
            ServerMsg::OpenMenu(m) if *target == Target::Client(a) => {
                Some(m.menu)
            }
            _ => None,
        })
        .expect("using the furnace opens a menu");
    (s, a, b, furnace, menu)
}

fn closed_for(s: &Server, client: ClientId, menu: MenuId) -> bool {
    s.outbox.iter().any(|(target, msg)| {
        *target == Target::Client(client)
            && matches!(msg, ServerMsg::MenuClosed(m) if m.menu == menu)
    })
}

#[test]
fn breaking_the_block_closes_its_menu() {
    let (mut s, a, b, furnace, menu) = furnace_open_by_a();
    s.outbox.clear();

    hold_break(&mut s, b, furnace);
    s.handle(b, BreakBlockMsg { id: EditId(0), pos: furnace }.into());

    assert!(closed_for(&s, a, menu), "{:?}", s.outbox);
    assert!(s.menus.is_empty());
    assert!(s.player_menus.is_empty());
    assert!(s.menus_by_pos.is_empty());
}

#[test]
fn closing_from_the_client_forgets_the_menu_silently() {
    let (mut s, a, _, _, menu) = furnace_open_by_a();
    s.outbox.clear();

    s.handle(a, CloseMenuMsg { menu }.into());

    assert!(!closed_for(&s, a, menu));
    assert!(s.menus.is_empty());
}

#[test]
fn other_players_cannot_close_a_menu() {
    let (mut s, _, b, _, menu) = furnace_open_by_a();

    s.handle(b, CloseMenuMsg { menu }.into());

    assert!(s.menus.contains_key(&menu));
}

#[test]
fn disconnecting_forgets_the_players_menus() {
    let (mut s, a, _, _, _) = furnace_open_by_a();

    s.disconnect_client(a);
    // Must not try to send updates to the gone client.
    s.tick();

    assert!(s.menus.is_empty());
    assert!(s.player_menus.is_empty());
}

#[test]
fn opening_another_menu_replaces_the_first() {
    let (mut s, a, _, furnace, first) = furnace_open_by_a();

    s.handle(a, UseBlockMsg { pos: furnace }.into());

    assert!(!s.menus.contains_key(&first));
    assert_eq!(s.menus.len(), 1);
}

/// Block entity that places its block back when removed.
struct Respawning;

impl BlockEntity for Respawning {
    fn tick(&mut self, _ctx: &mut BlockCtx<'_>) {}

    fn on_removed(&mut self, ctx: &mut BlockCtx<'_>) {
        let block = ctx.registries.blocks.get_id("respawning").unwrap();
        ctx.place_block(block, ctx.pos);
    }

    fn save(&self) -> Vec<u8> {
        Vec::new()
    }
}

impl BlockEntityType for Respawning {
    fn create(&self) -> Box<dyn BlockEntity> {
        Box::new(Self)
    }

    fn load(
        &self,
        _bytes: &[u8],
    ) -> Result<Box<dyn BlockEntity>, Box<dyn std::error::Error>> {
        Ok(Box::new(Self))
    }
}

#[test]
fn block_placed_by_a_world_command_is_sent_to_every_client() {
    let (mut s, a, _, ground) = two_players();
    let entity =
        s.entities.insert_entity("respawning", Respawning).ok().unwrap();
    s.registries
        .blocks
        .insert(BlockDef {
            name: "respawning".into(),
            solid: true,
            texture: None,
            item: None,
            entity: Some(entity),
            seethrough: false,
            hardness: Some(1.0),
            tool: None,
            tier: None,
        })
        .unwrap();
    let respawning = s.registries.blocks.get_id("respawning").unwrap();
    s.change_block(ground, respawning, true);
    s.outbox.clear();

    let id = EditId(1);
    hold_break(&mut s, a, ground);
    s.handle(a, BreakBlockMsg { id, pos: ground }.into());
    // The rest of `tick`, minus `drain_outbox` so the messages stay visible.
    s.tick_entities();
    s.drain_world_commands();

    assert_eq!(s.world.get_block_or_air(ground), respawning);
    let answer = s.outbox.iter().position(|(target, msg)| {
        *target == Target::Client(a)
            && matches!(msg, ServerMsg::EditResult(m) if m.id == id)
    });
    let change = BlockChangedMsg { pos: ground, block: respawning };
    let placed_back = s.outbox.iter().position(|(target, msg)| {
        *target == Target::HasChunk(ground.chunk())
            && matches!(msg, ServerMsg::BlockChanged(m) if *m == change)
    });
    // The breaker must get the change after its edit answer, or the answer
    // (air) would overwrite it on the client.
    assert!(answer.unwrap() < placed_back.unwrap());
}

/// `a` drops one coal from slot 0. Both players spawn at the same place, so
/// both have the item's chunk.
fn drop_coal(s: &mut Server, a: ClientId) -> DroppedItemId {
    give(s, a, 0, "nortech:coal", 3);
    s.outbox.clear();
    s.handle(a, DropItemMsg { slot: 0, amount: 1.try_into().unwrap() }.into());
    s.world.dropped_items().next().unwrap()
}

fn has_seen(s: &Server, client: ClientId, id: DroppedItemId) -> bool {
    let player = s.player_of_client(client).unwrap();
    s.player_state(player).seen_dropped_items.contains(&id)
}

#[test]
fn dropping_shows_the_item_to_players_with_its_chunk() {
    let (mut s, a, b, _) = two_players();
    let id = drop_coal(&mut s, a);
    for client in [a, b] {
        assert!(has_seen(&s, client, id));
        assert!(sent_to(&s, client, |m| matches!(
            m,
            ServerMsg::ItemDropped(msg) if msg.id == id
        )));
    }
}

#[test]
fn updates_follow_the_players_that_saw_the_item() {
    let (mut s, a, b, _) = two_players();
    let id = drop_coal(&mut s, a);
    let chunk = s.world.get_dropped_item(id).unwrap().chunk_pos();
    // `b` no longer has the chunk, without having been told to unload it.
    s.clients.get_mut(&b).unwrap().sent_chunks.remove(&chunk);
    s.outbox.clear();

    s.send_dropped_item_update(id);
    for client in [a, b] {
        assert!(sent_to(&s, client, |m| matches!(
            m,
            ServerMsg::DroppedItemUpdate(msg) if msg.id == id
        )));
    }
}

#[test]
fn deleting_tells_every_player_that_saw_the_item() {
    let (mut s, a, b, _) = two_players();
    let id = drop_coal(&mut s, a);
    s.outbox.clear();

    s.delete_dropped_item(id);
    for client in [a, b] {
        assert!(!has_seen(&s, client, id));
        assert!(sent_to(&s, client, |m| matches!(
            m,
            ServerMsg::DroppedItemsDelete(msg) if msg.id == id
        )));
    }
}

#[test]
fn unloading_a_chunk_forgets_its_items_for_that_player_only() {
    let (mut s, a, b, _) = two_players();
    let id = drop_coal(&mut s, a);
    let chunk = s.world.get_dropped_item(id).unwrap().chunk_pos();
    s.outbox.clear();

    s.forget_dropped_items_in_chunk(b, chunk);
    assert!(has_seen(&s, a, id));
    assert!(!has_seen(&s, b, id));
    assert!(sent_to(&s, b, |m| matches!(
        m,
        ServerMsg::DroppedItemsDelete(msg) if msg.id == id
    )));
    assert!(!sent_to(&s, a, |m| matches!(m, ServerMsg::DroppedItemsDelete(_))));
}

fn break_with(block: &str, tool: Option<&str>) -> (bool, Vec<String>) {
    let (mut s, a, _, ground) = two_players();
    let id = s.registries.blocks.get_id(block).unwrap();
    s.set_block(ground, id, false);
    if let Some(tool) = tool {
        give(&mut s, a, 0, tool, 1);
    }
    assert_eq!(s.world.dropped_items().count(), 0);

    hold_break(&mut s, a, ground);
    s.handle(a, BreakBlockMsg { id: EditId(11), pos: ground }.into());

    let dropped = s
        .world
        .dropped_items()
        .map(|d| {
            let item = s.world.get_dropped_item(d).unwrap().item();
            s.registries.items.name(item).to_owned()
        })
        .collect();
    (is_broken(&s, ground), dropped)
}

#[test]
fn tiered_block_broken_by_hand_drops_nothing() {
    assert_eq!(break_with("nortech:stone", None), (true, vec![]));
}

#[test]
fn tiered_block_broken_with_matching_tier_drops_its_item() {
    let expected = (true, vec!["nortech:stone".to_owned()]);
    assert_eq!(
        break_with("nortech:stone", Some("nortech:wood_pickaxe")),
        expected
    );
}

#[test]
fn tiered_block_broken_with_higher_tier_drops_its_item() {
    let expected = (true, vec!["nortech:stone".to_owned()]);
    assert_eq!(
        break_with("nortech:stone", Some("nortech:iron_pickaxe")),
        expected
    );
}

#[test]
fn iron_ore_broken_with_wood_pickaxe_drops_it() {
    let expected = (true, vec!["nortech:iron_ore".to_owned()]);
    assert_eq!(
        break_with("nortech:iron_ore", Some("nortech:wood_pickaxe")),
        expected
    );
}

#[test]
fn iron_ore_broken_with_iron_pickaxe_drops_it() {
    let expected = (true, vec!["nortech:iron_ore".to_owned()]);
    assert_eq!(
        break_with("nortech:iron_ore", Some("nortech:iron_pickaxe")),
        expected
    );
}

#[test]
fn tiered_block_broken_with_wrong_tool_kind_drops_nothing() {
    assert_eq!(
        break_with("nortech:stone", Some("nortech:iron_shovel")),
        (true, vec![])
    );
}

#[test]
fn untiered_block_broken_by_hand_drops_its_item() {
    assert_eq!(
        break_with("nortech:dirt", None),
        (true, vec!["nortech:dirt".to_owned()])
    );
}

#[test]
fn refused_break_drops_nothing() {
    let (mut s, a, _, ground) = two_players();
    give(&mut s, a, 0, "nortech:wood_pickaxe", 1);
    let stone = s.registries.blocks.get_id("nortech:stone").unwrap();
    s.set_block(ground, stone, false);
    // Never started breaking, so the break is refused.
    s.handle(a, BreakBlockMsg { id: EditId(12), pos: ground }.into());

    assert!(!is_broken(&s, ground));
    assert_eq!(s.world.dropped_items().count(), 0);
}

#[test]
fn shipped_tiers_are_ordered_wood_then_iron() {
    let s = Server::default();
    let level = |name| s.registries.tiers.get(name).unwrap().level;
    assert!(level("nortech:wood") < level("nortech:iron"));
}

fn named_stack(s: &Server, name: &str, count: u32) -> ItemStack {
    ItemStack {
        item: ItemType {
            id: s.registries.items.get_id(name).unwrap(),
            metadata: ItemMetadata::default(),
        },
        count: count.try_into().unwrap(),
    }
}

fn counts(s: &Server, player: PlayerId) -> Vec<Option<(String, u32)>> {
    let inventory = &s.player_state(player).inventory;
    (0..inventory.slot_count())
        .map(|slot| {
            let stack = inventory.get(slot)?;
            let name = s.registries.items.name(stack.id()).to_owned();
            Some((name, stack.count().get()))
        })
        .collect()
}

#[test]
fn given_items_fill_matching_stacks_then_empty_slots() {
    let (mut s, a, _, _) = two_players();
    let player = s.player_of_client(a).unwrap();
    let stone = |n| Some(("nortech:stone".to_owned(), n));
    give(&mut s, a, 1, "nortech:stone", 10);
    s.outbox.clear();

    let items = vec![
        named_stack(&s, "nortech:wood_pickaxe", 1),
        named_stack(&s, "nortech:stone", 123),
        named_stack(&s, "nortech:iron_pickaxe", 1),
    ];
    s.give_to_player_and_drop_remaining(player, items);

    let got = counts(&s, player);
    assert_eq!(got[0], Some(("nortech:wood_pickaxe".to_owned(), 1)));
    assert_eq!(got[1], stone(64));
    assert_eq!(got[2], stone(64));
    assert_eq!(got[3], stone(5));
    assert_eq!(got[4], Some(("nortech:iron_pickaxe".to_owned(), 1)));
    assert!(got[5..].iter().all(Option::is_none));
    assert_eq!(s.world.dropped_items().count(), 0);
    assert!(sent_to(&s, a, |m| matches!(m, ServerMsg::InventorySync(_))));
}

#[test]
fn given_items_that_do_not_fit_are_dropped() {
    let (mut s, a, _, _) = two_players();
    let player = s.player_of_client(a).unwrap();
    for slot in 1..INVENTORY_CAPACITY as usize {
        give(&mut s, a, slot, "nortech:dirt", 1);
    }

    let items = vec![named_stack(&s, "nortech:stone", 100)];
    s.give_to_player_and_drop_remaining(player, items);

    assert_eq!(counts(&s, player)[0], Some(("nortech:stone".to_owned(), 64)));
    let dropped: Vec<_> = s
        .world
        .dropped_items()
        .map(|id| s.world.get_dropped_item(id).unwrap().stack().count().get())
        .collect();
    assert_eq!(dropped, [36]);
}
