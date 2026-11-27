use std::thread::JoinHandle;

use bevy::{platform::cell::SyncCell, prelude::*};
use nortech_core::protocol::{
    ClientMsg, HelloMsg, ServerMsg,
    channel::{ChannelConnection, channel_pair},
    transport::{Connection, Disconnected},
};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

use crate::{Welcomed, sets::ClientSet, world::WorldRes};

pub struct NetPlugin;

#[derive(Resource)]
pub struct ClientConnectionRes(
    pub SyncCell<ChannelConnection<ClientMsg, ServerMsg>>,
);

#[allow(unused)]
#[derive(Resource)]
pub struct IntegratedServer(Option<JoinHandle<Server>>);

impl NetPlugin {
    fn start_server(mut commands: Commands) {
        let (mut for_client, for_server) = channel_pair();
        let (clients_tx, clients_rx) = std::sync::mpsc::channel::<
            Box<dyn Connection<ServerMsg, ClientMsg>>,
        >();
        clients_tx.send(Box::new(for_server)).unwrap();
        for_client
            .send(HelloMsg { name: "PaulPPP".into() }.into())
            .expect("integrated server just started");
        let handle = std::thread::spawn(move || {
            run_server(Server::new(NoiseGen::new(0xdead_beef)), clients_rx)
        });
        drop(clients_tx);
        commands
            .insert_resource(ClientConnectionRes(SyncCell::new(for_client)));
        commands.insert_resource(IntegratedServer(Some(handle)));
    }

    fn drain_server_messages(
        mut commands: Commands,
        mut conn: ResMut<ClientConnectionRes>,
        mut world: ResMut<WorldRes>,
    ) {
        let conn = conn.0.get();
        loop {
            match conn.try_recv() {
                Ok(Some(msg)) => match msg {
                    ServerMsg::Welcome(welcome_msg) => {
                        commands.trigger(Welcomed {
                            player_id: welcome_msg.player_id,
                            spawn: welcome_msg.spawn,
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
                },
                Ok(None) => break,
                Err(Disconnected) => {
                    eprintln!("Server disconnected !");
                    break;
                }
            }
        }
    }
}

impl Plugin for NetPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::start_server);
        app.add_systems(
            Update,
            Self::drain_server_messages.in_set(ClientSet::Receive),
        );
    }
}
