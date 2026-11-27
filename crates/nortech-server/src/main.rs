use std::{net::TcpListener, sync::mpsc, thread};

use nortech_core::protocol::{
    ClientMsg, ServerMsg, network::NetworkConnection, transport::Connection,
};
use nortech_server::{Server, run_server, world_gen::noise_gen::NoiseGen};

fn main() {
    let seed = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0xdead_beef);
    let addr = std::env::args().nth(2).unwrap_or_else(|| "127.0.0.1:0".into());
    let tcp = TcpListener::bind(addr).unwrap();
    let local_addr = tcp.local_addr().unwrap();
    eprintln!("[server] starting, seed {seed}, address = {local_addr}");

    let (client_tx, new_clients) = mpsc::channel();
    thread::spawn(move || {
        for stream in tcp.incoming() {
            let stream = match stream {
                Ok(stream) => stream,
                Err(err) => {
                    eprintln!("[server] accept failed: {err}");
                    continue;
                }
            };
            let conn: Box<dyn Connection<ServerMsg, ClientMsg>> =
                Box::new(NetworkConnection::new(stream));
            if client_tx.send(conn).is_err() {
                break;
            }
        }
    });

    let server = run_server(Server::new(NoiseGen::new(seed)), new_clients);
    eprintln!("[server] stopped");
    drop(server);
}
