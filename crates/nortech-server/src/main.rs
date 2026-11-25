use std::sync::mpsc;

use nortech_core::protocol::{ClientMsg, ServerMsg, transport::Connection};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0xdead_beef);
    eprintln!("[server] starting, seed {seed}");

    // TODO: Make this actually reachable via network
    let (_listener, new_clients) =
        mpsc::channel::<Box<dyn Connection<ServerMsg, ClientMsg>>>();

    let server = run_server(Server::new(NoiseGen::new(seed)), new_clients);
    eprintln!("[server] stopped");
    drop(server);
}
