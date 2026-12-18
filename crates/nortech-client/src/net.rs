use std::{net::TcpStream, thread::JoinHandle};

use bevy::{ecs::system::SystemParam, platform::cell::SyncCell, prelude::*};
use nortech_base::Nortech;
use nortech_core::{
    inventory::{ExtractResponse, InsertResponse, Inventory},
    player::PlayerPosition,
    protocol::{
        BlockChangedMsg, ChunkDataMsg, ChunkUnloadMsg, ClientMsg,
        DroppedItemDeleteMsg, DroppedItemMergeMsg, DroppedItemUpdateMsg,
        EditResultMsg, HeldSyncMsg, HelloMsg, InventorySyncMsg,
        InventoryUpdateAction, InventoryUpdateMsg, ItemDroppedMsg,
        MenuClosedMsg, MenuUpdateMsg, PlayerConnectedMsg,
        PlayerDisconnectedMsg, PlayerMovedMsg, ServerMsg, WelcomeMsg,
        channel::channel_pair,
        network::NetworkConnection,
        transport::{Connection, ConnectionError},
    },
    registry::items::ItemRegistry,
};
use nortech_server::{Server, run_server};

use crate::{
    dropped_items::{
        DroppedItemAppeared, DroppedItemMoved, DroppedItemRemoved,
        DroppedItemsMerged,
    },
    logging::Logger,
    menus::view::ServerMenu,
    other_players::{PlayerAppeared, PlayerLeft, RemotePlayerMoved},
    player::{
        Player, PlayerIdComponent,
        inventory::InventoryComponent,
        movement::{PhysicalTranslation, PreviousPhysicalTranslation},
    },
    registry::{BlockRegistryRes, ItemRegistryRes, TierRegistryRes},
    sets::ClientSet,
    ui::held::HeldStack,
    world::{
        WorldRes,
        prediction::{edits::PendingEdits, movement::PendingMovements},
    },
};

pub struct NetPlugin {
    pub player_name: String,
    pub server_addr: Option<String>,
    pub seed: u32,
    pub world_gen: String,
}

#[derive(Resource)]
struct ServerAddr(Option<String>);

#[derive(Resource)]
struct ClientSeed(u32);

#[derive(Resource)]
struct ClientWorldGen(String);

#[derive(Resource)]
struct PlayerName(String);

type BoxedConnection = Box<dyn Connection<ClientMsg, ServerMsg>>;

/// The registries the server sends in its welcome.
#[derive(SystemParam)]
pub struct ServerRegistries<'w> {
    blocks: ResMut<'w, BlockRegistryRes>,
    items: ResMut<'w, ItemRegistryRes>,
    tiers: ResMut<'w, TierRegistryRes>,
}

#[derive(Resource)]
pub struct ClientConnectionRes(SyncCell<BoxedConnection>);

impl ClientConnectionRes {
    pub fn send(
        &mut self,
        msg: impl Into<ClientMsg> + std::fmt::Debug,
        logger: &Logger,
    ) -> Result<(), ConnectionError> {
        logger.info(format!("sending message to server {msg:?}"));
        self.0.get().as_mut().send(msg.into())
    }

    #[allow(unused)]
    pub fn try_recv(&mut self) -> Result<Option<ServerMsg>, ConnectionError> {
        self.0.get().as_mut().try_recv()
    }
}

impl NetPlugin {
    fn connect(
        mut commands: Commands,
        player_name: Res<PlayerName>,
        addr: Res<ServerAddr>,
        client_seed: Res<ClientSeed>,
        client_world_gen: Res<ClientWorldGen>,
        logger: Res<Logger>,
    ) {
        let (mut conn, _): (BoxedConnection, _) = if let Some(addr) = &addr.0 {
            let stream = TcpStream::connect(addr).unwrap_or_else(|err| {
                panic!("could not connect to server at {addr}: {err}")
            });
            logger.info(format!("connected to {addr}"));
            (Box::new(NetworkConnection::new(stream)), None)
        } else {
            let (for_client, handle) = Self::start_integrated_server(
                client_seed.0,
                client_world_gen.0.clone(),
            );
            (Box::new(for_client), Some(handle))
        };
        conn.send(HelloMsg { name: player_name.0.clone() }.into())
            .expect("server just accepted the connection");
        commands.insert_resource(ClientConnectionRes(SyncCell::new(conn)));
    }

    fn start_integrated_server(
        seed: u32,
        world_gen: String,
    ) -> (impl Connection<ClientMsg, ServerMsg> + 'static, JoinHandle<Server>)
    {
        let (for_client, for_server) = channel_pair();
        let (clients_tx, clients_rx) = std::sync::mpsc::channel::<
            Box<dyn Connection<ServerMsg, ClientMsg>>,
        >();
        clients_tx.send(Box::new(for_server)).unwrap();
        let handle = std::thread::spawn(move || {
            run_server(
                Server::new(vec![Box::new(Nortech)], &world_gen, seed).unwrap(),
                clients_rx,
            )
        });
        drop(clients_tx);
        (for_client, handle)
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn drain_server_messages(
        mut commands: Commands,
        mut conn: ResMut<ClientConnectionRes>,
        mut world: ResMut<WorldRes>,
        mut edits: ResMut<PendingEdits>,
        mut inventory: Single<&mut InventoryComponent, With<Player>>,
        mut registries: ServerRegistries,
        logger: Res<Logger>,
        mut server_menu: Option<ResMut<ServerMenu>>,
        mut movements: ResMut<PendingMovements>,
        mut player: Single<
            (
                &mut PhysicalTranslation,
                &mut PreviousPhysicalTranslation,
                &mut PlayerIdComponent,
                &mut Transform,
            ),
            With<Player>,
        >,
    ) {
        let conn = conn.0.get();
        let mut new_menu: Option<Option<ServerMenu>> = None;
        loop {
            match conn.try_recv() {
                Ok(Some(msg)) => {
                    handle_server_message(
                        &mut commands,
                        &mut world,
                        &mut edits,
                        &mut inventory,
                        &mut registries,
                        &logger,
                        &mut server_menu,
                        &mut new_menu,
                        &mut movements,
                        &mut player,
                        msg,
                    );
                }
                Ok(None) => break,
                Err(error) => {
                    if !handle_error(&logger, error) {
                        break;
                    }
                }
            }
        }

        if let Some(new_menu) = new_menu {
            update_menu(commands, new_menu);
        }
    }
}

fn handle_error(logger: &Res<'_, Logger>, error: ConnectionError) -> bool {
    match error {
        ConnectionError::Disconnected => {
            logger.info("Server disconnected !".to_owned());
            return false;
        }
        ConnectionError::MessageTooLarge { .. } => {
            logger.error(format!("Can't read from server anymore: {error}"));
            return false;
        }
        ConnectionError::Io(error) => logger
            .error(format!("Io error while receiving from server {error}")),
        ConnectionError::Serialize(error_kind)
        | ConnectionError::Deserialize(error_kind) => {
            logger.error(format!(
                "Serde error while receiving from server {error_kind}"
            ));
        }
    }
    true
}

#[allow(clippy::too_many_arguments, clippy::option_option)]
fn handle_server_message(
    commands: &mut Commands,
    world: &mut ResMut<WorldRes>,
    edits: &mut ResMut<PendingEdits>,
    inventory: &mut Single<&mut InventoryComponent, With<Player>>,
    registries: &mut ServerRegistries,
    logger: &Res<Logger>,
    server_menu: &mut Option<ResMut<ServerMenu>>,
    new_menu: &mut Option<Option<ServerMenu>>,
    movements: &mut ResMut<PendingMovements>,
    player: &mut Single<
        (
            &mut PhysicalTranslation,
            &mut PreviousPhysicalTranslation,
            &mut PlayerIdComponent,
            &mut Transform,
        ),
        With<Player>,
    >,
    msg: ServerMsg,
) {
    logger.info(format!("received message from server: {msg:?}"));
    match msg {
        ServerMsg::Welcome(welcome) => {
            handle_welcome(
                commands, inventory, registries, player, logger, welcome,
            );
        }
        ServerMsg::ChunkData(chunk_data) => {
            handle_chunk_data(commands, world, &*edits, chunk_data);
        }
        ServerMsg::ChunkUnload(chunk_unload) => {
            handle_chunk_unload(world, chunk_unload);
        }
        ServerMsg::BlockChanged(block_changed) => {
            handle_block_changed(world, &*edits, block_changed);
        }
        ServerMsg::EditResult(edit_result) => {
            handle_edit_result(world, edits, edit_result, logger);
        }
        ServerMsg::InventoryUpdate(update) => {
            handle_inventory_update(
                inventory,
                &registries.items,
                update,
                logger,
            );
        }
        ServerMsg::InventorySync(sync) => {
            handle_inventory_sync(inventory, sync, logger);
        }
        ServerMsg::OpenMenu(open_menu) => {
            *new_menu = Some(Some(ServerMenu {
                id: open_menu.menu,
                view: open_menu.view,
            }));
        }
        ServerMsg::MenuUpdate(menu_update) => {
            let menu = match new_menu {
                Some(menu) => menu.as_mut(),
                None => server_menu.as_deref_mut(),
            };
            if let Err(e) = handle_menu_update(menu, menu_update) {
                logger.info(e);
            }
        }
        ServerMsg::MenuClosed(menu_closed) => {
            let menu = match &*new_menu {
                Some(menu) => menu.as_ref(),
                None => server_menu.as_deref(),
            };
            match handle_menu_closed(menu, menu_closed) {
                Ok(()) => *new_menu = Some(None),
                Err(e) => logger.info(e),
            }
        }
        ServerMsg::HeldSync(held_sync) => {
            handle_held_sync(commands, held_sync);
        }
        ServerMsg::PlayerConnected(player_connected) => {
            handle_player_connected(commands, player_connected);
        }
        ServerMsg::PlayerMoved(player_moved) => {
            handle_player_moved(commands, player, movements, player_moved);
        }
        ServerMsg::PlayerDisconnected(player_disconnected) => {
            handle_player_disconnected(commands, player_disconnected);
        }
        ServerMsg::ItemDropped(item_dropped) => {
            handle_item_dropped(commands, item_dropped);
        }
        ServerMsg::DroppedItemUpdate(dropped_item_update) => {
            handle_dropped_item_update(commands, dropped_item_update);
        }
        ServerMsg::DroppedItemsMerge(dropped_item_merge) => {
            handle_dropped_item_merge(commands, dropped_item_merge);
        }
        ServerMsg::DroppedItemsDelete(dropped_item_delete) => {
            handle_dropped_item_delete(commands, dropped_item_delete);
        }
    }
}

fn update_menu(mut commands: Commands, new_menu: Option<ServerMenu>) {
    match new_menu {
        Some(menu) => commands.insert_resource(menu),
        None => commands.remove_resource::<ServerMenu>(),
    }
}

fn handle_inventory_update(
    inventory: &mut Inventory,
    registry: &ItemRegistry,
    update: InventoryUpdateMsg,
    logger: &Logger,
) {
    match update.action {
        InventoryUpdateAction::Insert { slot, item_stack } => {
            match inventory.insert(registry, slot, item_stack) {
                Ok(InsertResponse { leftover: Some(leftover) }) => logger
                    .warn(format!("Some leftovers after server request: {leftover:?}")),
                Ok(InsertResponse { leftover: None }) => (),
                Err(err) => logger.error(format!(
                    "Could not instert into slot as per server's request: {err:?}"
                )),
            }
        }
        InventoryUpdateAction::Extract { slot, max_ammount } => match inventory
            .extract(slot, max_ammount)
        {
            Ok(ExtractResponse { removed: Some(removed) }) => logger.info(
                format!("Some removed after server request: {removed:?}"),
            ),
            Ok(ExtractResponse { removed: None }) => {
                logger.warn("No removed after server request");
            }
            Err(err) => logger.error(format!(
                "Could not instert into slot as per server's request: {err:?}"
            )),
        },
    }
}

fn handle_inventory_sync(
    inventory: &mut Inventory,
    update: InventorySyncMsg,
    logger: &Logger,
) {
    let old_size = inventory.slot_count();
    let new_size = update.inventory.slot_count();
    *inventory = update.inventory;
    logger.info(format!(
        "Updated inventory, old size: {old_size}, new size: {new_size}"
    ));
}

fn handle_block_changed(
    world: &mut WorldRes,
    edits: &PendingEdits,
    block_changed: BlockChangedMsg,
) {
    let BlockChangedMsg { pos, block } = block_changed;
    if edits.server_changed(&mut world.world, pos, block) {
        world.chunks_to_mesh.push(pos.chunk());
    }
}

fn handle_edit_result(
    world: &mut WorldRes,
    edits: &mut PendingEdits,
    edit_result: EditResultMsg,
    logger: &Logger,
) {
    let EditResultMsg { id, pos, block } = edit_result;
    if edits.answered(&mut world.world, id, pos, block) {
        logger.warn(format!("Bad client-side prediction at {pos:?}"));
        world.chunks_to_mesh.push(pos.chunk());
    }
}

fn handle_chunk_unload(
    world: &mut ResMut<WorldRes>,
    chunk_unload: ChunkUnloadMsg,
) {
    // TODO: Add neighbouring chunks to the remeshing queue
    world.world.unload_chunk(chunk_unload.pos);
}

fn handle_chunk_data(
    commands: &mut Commands,
    world: &mut WorldRes,
    edits: &PendingEdits,
    chunk_data: ChunkDataMsg,
) {
    let pos = chunk_data.pos;
    for info in chunk_data.players_in_chunk {
        commands.write_message(PlayerAppeared::from(info));
    }
    // Replacing a loaded chunk can turn blocks into air, uncovering faces of
    // neighbours without a mesh: treat it like an edit.
    let was_loaded = world.world.is_loaded(pos);
    world.world.add_chunk_unchecked(pos, chunk_data.chunk);
    // The snapshot may predate our pending edits in this chunk.
    edits.reapply(&mut world.world, pos);
    if was_loaded {
        world.chunks_to_mesh.push(pos);
    } else {
        world.chunks_received.push(pos);
    }
}

/// Applied right away, not deferred: the messages that follow in the same
/// frame (an inventory sync, for one) need the registries and the inventory.
fn handle_welcome(
    commands: &mut Commands,
    inventory: &mut InventoryComponent,
    registries: &mut ServerRegistries,
    player: &mut Single<
        (
            &mut PhysicalTranslation,
            &mut PreviousPhysicalTranslation,
            &mut PlayerIdComponent,
            &mut Transform,
        ),
        With<Player>,
    >,
    logger: &Logger,
    welcome: WelcomeMsg,
) {
    let WelcomeMsg {
        player_id,
        spawn,
        registries: new,
        inventory: inv,
        players,
    } = welcome;
    for info in players {
        commands.write_message(PlayerAppeared::from(info));
    }

    // Block textures are rebuilt by `BlockTexturesPlugin` when the registry
    // changes.
    registries.blocks.0 = new.blocks;
    registries.items.0 = new.items;
    registries.tiers.0 = new.tiers;
    logger.info(format!(
        "Loaded registries: {} blocks, {} items, {} tiers.",
        registries.blocks.len(),
        registries.items.len(),
        registries.tiers.len()
    ));

    let (translation, previous, id, transform) = &mut **player;
    transform.translation = spawn;
    translation.0 = spawn;
    previous.0 = spawn;
    id.0 = Some(player_id);
    **inventory = inv;
}

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ServerAddr(self.server_addr.clone()));
        app.insert_resource(PlayerName(self.player_name.clone()));
        app.insert_resource(ClientSeed(self.seed));
        app.insert_resource(ClientWorldGen(self.world_gen.clone()));
        app.add_systems(Startup, Self::connect);
        app.add_systems(
            Update,
            Self::drain_server_messages.in_set(ClientSet::Receive),
        );
    }
}

fn handle_menu_update(
    server_menu: Option<&mut ServerMenu>,
    menu_update: MenuUpdateMsg,
) -> Result<(), &'static str> {
    let Some(server_menu) = server_menu else {
        return Err("Tried to update a menu when none is open");
    };
    if server_menu.id != menu_update.menu {
        return Err("Tried to update a menu that isn't the one currently open");
    }
    server_menu.view = menu_update.view;
    Ok(())
}

/// Checks that `menu_closed` is for `server_menu`, which the caller then
/// removes.
fn handle_menu_closed(
    server_menu: Option<&ServerMenu>,
    menu_closed: MenuClosedMsg,
) -> Result<(), &'static str> {
    let Some(server_menu) = server_menu else {
        return Err("Tried to close a menu when none is open");
    };
    if server_menu.id != menu_closed.menu {
        return Err("Tried to close a menu that isn't the one currently open");
    }
    Ok(())
}

fn handle_held_sync(commands: &mut Commands, held_sync: HeldSyncMsg) {
    commands.insert_resource(HeldStack(held_sync.held));
}

fn handle_player_connected(
    commands: &mut Commands,
    player_connected: PlayerConnectedMsg,
) {
    commands.write_message(PlayerAppeared {
        id: player_connected.player,
        name: player_connected.name,
        pos: player_connected.position.position,
    });
}

fn handle_player_moved(
    commands: &mut Commands,
    player: &mut Single<
        (
            &mut PhysicalTranslation,
            &mut PreviousPhysicalTranslation,
            &mut PlayerIdComponent,
            &mut Transform,
        ),
        With<Player>,
    >,
    movements: &mut ResMut<PendingMovements>,
    player_move: PlayerMovedMsg,
) {
    let Some(player_id) = player.2.0 else {
        return;
    };
    if player_id != player_move.player {
        commands.write_message(RemotePlayerMoved {
            id: player_move.player,
            pos: player_move.translation,
        });
        return;
    }
    if let Some(earliest) = movements.earliest()
        && earliest.is_newer(player_move.id)
    {
        return;
    }
    movements.flush_out_of_date(player_move.id);

    let previous_delta = player.1.0 - player.0.0;

    let new_position = movements.reapply(PlayerPosition {
        position: player_move.translation,
        yaw: player_move.yaw,
        pitch: player_move.pitch,
    });
    player.0.0 = new_position.position;
    player.1.0 = new_position.position + previous_delta;
}

fn handle_player_disconnected(
    commands: &mut Commands,
    player_disconnected: PlayerDisconnectedMsg,
) {
    commands.write_message(PlayerLeft { id: player_disconnected.player });
}

fn handle_item_dropped(commands: &mut Commands, item_dropped: ItemDroppedMsg) {
    commands.write_message(DroppedItemAppeared {
        id: item_dropped.id,
        pos: item_dropped.pos,
        stack: item_dropped.item,
    });
}

fn handle_dropped_item_update(
    commands: &mut Commands,
    dropped_item_update: DroppedItemUpdateMsg,
) {
    commands.write_message(DroppedItemMoved {
        id: dropped_item_update.id,
        pos: dropped_item_update.pos,
    });
}

fn handle_dropped_item_merge(
    commands: &mut Commands,
    dropped_item_merge: DroppedItemMergeMsg,
) {
    commands.write_message(DroppedItemsMerged {
        items: dropped_item_merge.items,
        new_id: dropped_item_merge.new_id,
        pos: dropped_item_merge.pos,
    });
}

fn handle_dropped_item_delete(
    commands: &mut Commands,
    dropped_item_delete: DroppedItemDeleteMsg,
) {
    commands.write_message(DroppedItemRemoved { id: dropped_item_delete.id });
}
