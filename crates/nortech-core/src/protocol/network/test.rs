use std::{
    net::{TcpListener, TcpStream},
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::protocol::{
    network::NetworkConnection,
    transport::{Connection, ConnectionError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum MsgA {
    Hello,
    World,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
enum MsgB {
    How,
    Are,
    You,
}

pub fn alice_bob<A: Send + Sync, B: Send + Sync>()
-> (NetworkConnection<A, B>, NetworkConnection<B, A>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let local_addr = listener.local_addr().unwrap();
    let local_stream = TcpStream::connect(local_addr).unwrap();
    let (accept_stream, _addr) = listener.accept().unwrap();
    let alice = NetworkConnection::<A, B>::new(local_stream);
    let bob = NetworkConnection::<B, A>::new(accept_stream);
    (alice, bob)
}

fn recv_timeout<
    Out: Send + Sync + Serialize,
    In: Send + Sync + for<'de> Deserialize<'de>,
>(
    conn: &mut NetworkConnection<Out, In>,
) -> Result<Option<In>, ConnectionError> {
    let deadline = Instant::now() + Duration::from_secs(1);
    while Instant::now() < deadline {
        match conn.try_recv() {
            Ok(None) => thread::sleep(Duration::from_millis(1)),
            other => return other,
        }
    }
    Ok(None)
}

#[test]
fn loopback_test() {
    let (mut alice, mut bob) = alice_bob::<MsgA, MsgB>();
    alice.send(MsgA::Hello).unwrap();
    assert_eq!(recv_timeout(&mut bob).unwrap(), Some(MsgA::Hello));
    alice.send(MsgA::World).unwrap();
    assert_eq!(recv_timeout(&mut bob).unwrap(), Some(MsgA::World));
    assert_eq!(bob.try_recv().unwrap(), None);
    bob.send(MsgB::How).unwrap();
    assert_eq!(recv_timeout(&mut alice).unwrap(), Some(MsgB::How));
    bob.send(MsgB::Are).unwrap();
    assert_eq!(recv_timeout(&mut alice).unwrap(), Some(MsgB::Are));
    bob.send(MsgB::You).unwrap();
    assert_eq!(recv_timeout(&mut alice).unwrap(), Some(MsgB::You));
    assert_eq!(alice.try_recv().unwrap(), None);
}
