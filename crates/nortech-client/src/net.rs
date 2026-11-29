use std::{net::TcpStream, thread::JoinHandle};

use bevy::{platform::cell::SyncCell, prelude::*};
use nortech_core::protocol::{
    BlockChangedMsg, ChunkDataMsg, ChunkUnloadMsg, ClientMsg, HelloMsg,
    ServerMsg, WelcomeMsg,
    channel::channel_pair,
    network::NetworkConnection,
    transport::{Connection, Disconnected},
};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

use crate::{Welcomed, logging::Logger, sets::ClientSet, world::WorldRes};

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
    ) -> Result<(), Disconnected> {
        logger.info(format!("[client] sending message to server {msg:?}"));
        self.0.get().as_mut().send(msg.into())
    }

    #[allow(unused)]
    pub fn try_recv(&mut self) -> Result<Option<ServerMsg>, Disconnected> {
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
            logger.info(format!("[client] connected to {addr}"));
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
        mut world: ResMut<WorldRes>,
        logger: Res<Logger>,
    ) {
        let conn = conn.0.get();
        loop {
            match conn.try_recv() {
                Ok(Some(msg)) => {
                    logger.info(format!(
                        "[client] received message from server: {msg:?}"
                    ));
                    match msg {
                        ServerMsg::Welcome(welcome) => {
                            handle_welcome(&mut commands, welcome);
                        }
                        ServerMsg::ChunkData(chunk_data) => {
                            handle_chunk_data(&mut world, chunk_data);
                        }
                        ServerMsg::ChunkUnload(chunk_unload) => {
                            handle_chunk_unload(&mut world, chunk_unload);
                        }
                        ServerMsg::BlockChanged(block_changed) => {
                            handle_block_changed(
                                &mut world,
                                block_changed,
                                &logger,
                            );
                        }
                    }
                }
                Ok(None) => break,
                Err(Disconnected) => {
                    logger.info("Server disconnected !".to_owned());
                    break;
                }
            }
        }
    }
}

fn handle_block_changed(
    world: &mut ResMut<WorldRes>,
    block_changed: BlockChangedMsg,
    logger: &Logger,
) {
    let chunk = block_changed.pos.chunk();

    // If the client-side prediction was correct, we can just ignore that change
    if let Some(current_block) = world.world.get_block(block_changed.pos)
        && current_block == block_changed.block
    {
        logger.info(format!(
            "Good client-side prediction at {:?}",
            block_changed.pos
        ));
        return;
    }
    logger
        .warn(format!("Bad client-side prediction at {:?}", block_changed.pos));
    world.world.set_block(block_changed.pos, block_changed.block);
    world.chunks_to_mesh.push(chunk);
}

fn handle_chunk_unload(
    world: &mut ResMut<WorldRes>,
    chunk_unload: ChunkUnloadMsg,
) {
    // TODO: Add neighbouring chunks to the remeshing queue
    world.world.unload_chunk(chunk_unload.pos);
}

fn handle_chunk_data(world: &mut ResMut<WorldRes>, chunk_data: ChunkDataMsg) {
    world.world.add_chunk_unchecked(chunk_data.pos, chunk_data.chunk);
    world.chunks_to_mesh.push(chunk_data.pos);
}

fn handle_welcome(commands: &mut Commands, welcome: WelcomeMsg) {
    commands.trigger(Welcomed {
        player_id: welcome.player_id,
        spawn: welcome.spawn,
        registry: welcome.registry,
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
