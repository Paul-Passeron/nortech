use std::collections::HashSet;

use super::*;

const POSITIONS: [BlockPos; 4] = [
    BlockPos::new(0, 0, 0),
    BlockPos::new(7, 7, 7),
    BlockPos::new(-1, 100, -33),
    BlockPos::new(10_000, -5, 3),
];

#[test]
fn zero_chunks() {
    assert_eq!(closest_chunks(BlockPos::new(0, 0, 0), 0), vec![]);
}

#[test]
fn first_chunk_is_the_players() {
    for pos in POSITIONS {
        assert_eq!(closest_chunks(pos, 1), vec![pos.chunk()]);
        assert_eq!(closest_chunks(pos, 100)[0], pos.chunk());
    }
}

#[test]
fn exact_count_without_duplicates() {
    for count in [1, 2, 7, 27, 28, 100, 1024] {
        let chunks = closest_chunks(BlockPos::new(5, -3, 12), count);
        assert_eq!(chunks.len(), count);
        let unique: HashSet<_> = chunks.iter().collect();
        assert_eq!(unique.len(), count);
    }
}

#[test]
fn closest_first() {
    for pos in POSITIONS {
        let distances: Vec<_> = closest_chunks(pos, 200)
            .into_iter()
            .map(|c| doubled_squared_distance(pos, c))
            .collect();
        assert!(distances.is_sorted());
    }
}

/// No chunk left out is closer than the farthest one returned, checked
/// against a brute force search over a much larger cube.
#[test]
fn nothing_closer_is_missed() {
    for pos in POSITIONS {
        let count = 300;
        let chunks = closest_chunks(pos, count);
        let farthest = doubled_squared_distance(pos, chunks[count - 1]);
        let chosen: HashSet<_> = chunks.into_iter().collect();

        let center = pos.chunk();
        let r = 12;
        for (dx, dy, dz) in (-r..=r).flat_map(move |x| {
            (-r..=r).flat_map(move |y| (-r..=r).map(move |z| (x, y, z)))
        }) {
            let chunk = ChunkPos::new(
                center.x() + dx,
                center.y() + dy,
                center.z() + dz,
            );
            if !chosen.contains(&chunk) {
                assert!(
                    doubled_squared_distance(pos, chunk) >= farthest,
                    "{chunk:?} is closer than chosen chunks",
                );
            }
        }
    }
}
