use std::{
    collections::HashSet,
    sync::{
        Arc,
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread,
};

use nortech_core::{
    Chunk, ChunkPos, registry::blocks::BlockRegistry, world_gen::WorldGen,
};

pub const MAX_PENDING_CHUNKS: usize = 256;

pub struct ChunkGenerator {
    requests: Sender<ChunkPos>,
    chunks: Receiver<(ChunkPos, Chunk)>,
    pending: HashSet<ChunkPos>,
}

impl ChunkGenerator {
    pub fn new(generator: Arc<dyn WorldGen>, blocks: BlockRegistry) -> Self {
        let (requests, requests_rx) = channel::<ChunkPos>();
        let (chunks_tx, chunks) = channel();
        thread::Builder::new()
            .name("world gen".to_owned())
            .spawn(move || {
                for pos in requests_rx {
                    let chunk = generator.generate_chunk(pos, &blocks);
                    if chunks_tx.send((pos, chunk)).is_err() {
                        break;
                    }
                }
            })
            .expect("could not spawn the world gen thread");
        Self { requests, chunks, pending: HashSet::new() }
    }

    pub fn is_pending(&self, pos: ChunkPos) -> bool {
        self.pending.contains(&pos)
    }

    pub fn is_full(&self) -> bool {
        self.pending.len() >= MAX_PENDING_CHUNKS
    }

    pub fn request(&mut self, pos: ChunkPos) {
        if self.is_full() || !self.pending.insert(pos) {
            return;
        }
        self.requests.send(pos).expect("the world gen thread stopped");
    }

    pub fn try_recv(&mut self) -> Option<(ChunkPos, Chunk)> {
        match self.chunks.try_recv() {
            Ok((pos, chunk)) => {
                self.pending.remove(&pos);
                Some((pos, chunk))
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                panic!("the world gen thread stopped")
            }
        }
    }
}
