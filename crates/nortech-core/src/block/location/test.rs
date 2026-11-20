use crate::{BlockPos, ChunkPos, LocalPos};

#[test]
fn first_negative_chunk() {
    let block_pos = BlockPos::new(-1, 0, 0);
    assert_eq!(block_pos.chunk(), ChunkPos::new(-1, 0, 0));
    assert_eq!(block_pos.local(), LocalPos::new(15, 0, 0));
}

#[test]
fn second_positive_chunk() {
    let block_pos = BlockPos::new(16, 0, 0);
    assert_eq!(block_pos.chunk(), ChunkPos::new(1, 0, 0));
    assert_eq!(block_pos.local(), LocalPos::new(0, 0, 0));
}

#[test]
fn from_index_index_roundtrips() {
    for pos in LocalPos::all() {
        let index = pos.index();
        let from_index = LocalPos::from_index(index).unwrap();
        assert_eq!(pos, from_index);
    }
}
