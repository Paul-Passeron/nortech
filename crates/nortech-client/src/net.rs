use std::{net::TcpStream, thread::JoinHandle};

use bevy::{platform::cell::SyncCell, prelude::*};
use nortech_core::protocol::{
    ClientMsg, HelloMsg, ServerMsg,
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

#[allow(unused)]
#[derive(Resource)]
pub struct IntegratedServer(Option<JoinHandle<Server>>);

impl NetPlugin {
    fn connect(
        mut commands: Commands,
        addr: Res<ServerAddr>,
        logger: Res<Logger>,
    ) {
        let (mut conn, integrated): (BoxedConnection, _) =
            if let Some(addr) = &addr.0 {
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
        commands.insert_resource(IntegratedServer(integrated));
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
                        ServerMsg::Welcome(welcome_msg) => {
                            commands.trigger(Welcomed {
                                player_id: welcome_msg.player_id,
                                spawn: welcome_msg.spawn,
                                registry: welcome_msg.registry,
                            });
                        }
                        ServerMsg::ChunkData(chunk_data_msg) => {
                            world.world.add_chunk_unchecked(
                                chunk_data_msg.pos,
                                chunk_data_msg.chunk,
                            );
                            world.chunks_to_mesh.push(chunk_data_msg.pos);
                        }
                        ServerMsg::ChunkUnload(chunk_unload_msg) => {
                            world.world.unload_chunk(chunk_unload_msg.pos);
                        }
                        ServerMsg::BlockChanged(block_changed_msg) => {
                            let chunk = block_changed_msg.pos.chunk();
                            world.world.set_block(
                                block_changed_msg.pos,
                                block_changed_msg.block,
                            );
                            world.chunks_to_mesh.push(chunk);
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
