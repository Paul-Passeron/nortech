use std::{net::TcpStream, thread::JoinHandle};

use bevy::{platform::cell::SyncCell, prelude::*};
use nortech_core::{
    items::{ExtractResponse, InsertResponse, Inventory},
    protocol::{
        BlockChangedMsg, ChunkDataMsg, ChunkUnloadMsg, ClientMsg,
        EditResultMsg, HelloMsg, InventorySyncMsg, InventoryUpdateAction,
        InventoryUpdateMsg, MenuClosedMsg, MenuUpdateMsg, OpenMenuMsg,
        ServerMsg, WelcomeMsg,
        channel::channel_pair,
        network::NetworkConnection,
        transport::{Connection, ConnectionError},
    },
    registry::items::ItemRegistry,
};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

use crate::{
    Welcomed,
    logging::Logger,
    menus::view::ServerMenu,
    player::{Player, inventory::InventoryComponent},
    registry::ItemRegistryRes,
    sets::ClientSet,
    world::{WorldRes, prediction::PendingEdits},
};

pub struct NetPlugin {
    pub server_addr: Option<String>,
}

#[derive(Resource)]
struct ServerAddr(Option<String>);

type BoxedConnection = Box<dyn Connection<ClientMsg, ServerMsg>>;

#[derive(Resource)]
pub struct ClientConnectionRes(SyncCell<BoxedConnection>);

impl ClientConnectionRes {
    pub fn send(
        &mut self,
        msg: impl Into<ClientMsg> + std::fmt::Debug,
        logger: Res<Logger>,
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
        addr: Res<ServerAddr>,
        logger: Res<Logger>,
    ) {
        let (mut conn, _): (BoxedConnection, _) = if let Some(addr) = &addr.0 {
            let stream = TcpStream::connect(addr).unwrap_or_else(|err| {
                panic!("could not connect to server at {addr}: {err}")
            });
            logger.info(format!("connected to {addr}"));
            (Box::new(NetworkConnection::new(stream)), None)
        } else {
            let (for_client, handle) = Self::start_integrated_server();
            (Box::new(for_client), Some(handle))
        };
        conn.send(HelloMsg { name: "PaulPPP".into() }.into())
            .expect("server just accepted the connection");
        commands.insert_resource(ClientConnectionRes(SyncCell::new(conn)));
    }

    fn start_integrated_server()
    -> (impl Connection<ClientMsg, ServerMsg> + 'static, JoinHandle<Server>)
    {
        let (for_client, for_server) = channel_pair();
        let (clients_tx, clients_rx) = std::sync::mpsc::channel::<
            Box<dyn Connection<ServerMsg, ClientMsg>>,
        >();
        clients_tx.send(Box::new(for_server)).unwrap();
        let handle = std::thread::spawn(move || {
            run_server(Server::new(NoiseGen::new(0xdead_beef)), clients_rx)
        });
        drop(clients_tx);
        (for_client, handle)
    }

    fn drain_server_messages(
        mut commands: Commands,
        mut conn: ResMut<ClientConnectionRes>,
        mut voxel_world: ResMut<WorldRes>,
        mut edits: ResMut<PendingEdits>,
        mut inventory: Single<&mut InventoryComponent, With<Player>>,
        registry: Res<ItemRegistryRes>,
        logger: Res<Logger>,
    ) {
        let conn = conn.0.get();
        loop {
            match conn.try_recv() {
                Ok(Some(msg)) => {
                    logger
                        .info(format!("received message from server: {msg:?}"));
                    match msg {
                        ServerMsg::Welcome(welcome) => {
                            handle_welcome(&mut commands, welcome);
                        }
                        ServerMsg::ChunkData(chunk_data) => {
                            handle_chunk_data(
                                &mut voxel_world,
                                &edits,
                                chunk_data,
                            );
                        }
                        ServerMsg::ChunkUnload(chunk_unload) => {
                            handle_chunk_unload(&mut voxel_world, chunk_unload);
                        }
                        ServerMsg::BlockChanged(block_changed) => {
                            handle_block_changed(
                                &mut voxel_world,
                                &edits,
                                block_changed,
                            );
                        }
                        ServerMsg::EditResult(edit_result) => {
                            handle_edit_result(
                                &mut voxel_world,
                                &mut edits,
                                edit_result,
                                &logger,
                            );
                        }
                        ServerMsg::InventoryUpdate(update) => {
                            handle_inventory_update(
                                &mut inventory,
                                &registry,
                                update,
                                &logger,
                            );
                        }
                        ServerMsg::InventorySync(sync) => {
                            handle_inventory_sync(
                                &mut inventory,
                                sync,
                                &logger,
                            );
                        }
                        // TODO: hand these to the menu plugin.
                        ServerMsg::OpenMenu(open_menu) => {
                            handle_open_menu(&mut commands, open_menu);
                        }
                        // Queued so they apply after any `OpenMenu` received
                        // earlier in the same batch.
                        ServerMsg::MenuUpdate(menu_update) => {
                            commands.queue(move |world: &mut World| {
                                if let Err(e) =
                                    handle_menu_update(world, menu_update)
                                {
                                    world.resource::<Logger>().error(e);
                                }
                            });
                        }
                        ServerMsg::MenuClosed(menu_closed) => {
                            commands.queue(move |world: &mut World| {
                                if let Err(e) =
                                    handle_menu_closed(world, menu_closed)
                                {
                                    world.resource::<Logger>().error(e);
                                }
                            });
                        }
                    }
                }
                Ok(None) => break,
                Err(error) => match error {
                    ConnectionError::Disconnected => {
                        logger.info("Server disconnected !".to_owned());
                        break;
                    }
                    ConnectionError::Io(error) => logger.error(format!(
                        "Io error while receiving from server {error}"
                    )),
                    ConnectionError::Serialize(error_kind)
                    | ConnectionError::Deserialize(error_kind) => {
                        logger.error(format!(
                            "Serde error while receiving from server {error_kind}"
                        ));
                    }
                },
            }
        }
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
    world: &mut WorldRes,
    edits: &PendingEdits,
    chunk_data: ChunkDataMsg,
) {
    world.world.add_chunk_unchecked(chunk_data.pos, chunk_data.chunk);
    // The snapshot may predate our pending edits in this chunk.
    edits.reapply(&mut world.world, chunk_data.pos);
    world.chunks_to_mesh.push(chunk_data.pos);
}

fn handle_welcome(commands: &mut Commands, welcome: WelcomeMsg) {
    commands.trigger(Welcomed {
        player_id: welcome.player_id,
        spawn: welcome.spawn,
        registries: welcome.registries,
        inventory: welcome.inventory,
    });
}

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ServerAddr(self.server_addr.clone()));
        app.add_systems(Startup, Self::connect);
        app.add_systems(
            Update,
            Self::drain_server_messages.in_set(ClientSet::Receive),
        );
    }
}

fn handle_open_menu(commands: &mut Commands, open_menu: OpenMenuMsg) {
    commands.insert_resource(ServerMenu {
        id: open_menu.menu,
        view: open_menu.view,
    });
}

fn handle_menu_update(
    world: &mut World,
    menu_update: MenuUpdateMsg,
) -> Result<(), &'static str> {
    let Some(mut server_menu) = world.get_resource_mut::<ServerMenu>() else {
        return Err("Tried to update a menu when none is open");
    };
    if server_menu.id != menu_update.menu {
        return Err("Tried to update a menu that isn't the one currently open");
    }
    server_menu.view = menu_update.view;
    Ok(())
}

fn handle_menu_closed(
    world: &mut World,
    menu_closed: MenuClosedMsg,
) -> Result<(), &'static str> {
    let Some(server_menu) = world.get_resource::<ServerMenu>() else {
        return Err("Tried to close a menu when none is open");
    };
    if server_menu.id != menu_closed.menu {
        return Err("Tried to close a menu that isn't the one currently open");
    }
    world.remove_resource::<ServerMenu>();
    Ok(())
}
