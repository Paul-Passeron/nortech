use std::{net::TcpListener, sync::mpsc, thread};

use clap::Parser;
use nortech_base::{DEFAULT_WORLD_GEN, Nortech};
use nortech_core::protocol::{
    ClientMsg, ServerMsg, network::NetworkConnection, transport::Connection,
};
use nortech_server::{Server, run_server};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct CliArgs {
    #[arg(short, long, default_value_t = 0xdead_beef)]
    pub seed: u32,

    #[arg(short, long, default_value_t = "127.0.0.1:0".into())]
    pub address: String,

    #[arg(short, long, default_value_t = DEFAULT_WORLD_GEN.into())]
    pub world_gen: String,
}

fn main() {
    let args = CliArgs::parse();
    let tcp = TcpListener::bind(args.address).unwrap();
    let local_addr = tcp.local_addr().unwrap();
    eprintln!("[server] starting, seed {}, address = {local_addr}", args.seed);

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

    let server = match Server::new(
        vec![Box::new(Nortech)],
        DEFAULT_WORLD_GEN,
        args.seed,
    ) {
        Ok(server) => server,
        Err(err) => {
            eprintln!("[server] [error] Error creating server:\n{err}");
            return;
        }
    };

    let server = run_server(server, new_clients);
    eprintln!("[server] stopped");
    drop(server);
}
