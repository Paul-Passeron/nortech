pub const TREE_CELL: i32 = 8;

pub const TREE_CHANCE: u64 = 24;

pub const LEAF_RADIUS: i32 = 2;

pub const TRUNK_MIN: i32 = 4;
pub const TRUNK_MAX: i32 = 6;

pub const SPAWN_CLEAR_RADIUS: i32 = 4;

const OFFSET_RANGE: i32 = TREE_CELL - 2 * LEAF_RADIUS;

const _: () = assert!(OFFSET_RANGE > 0, "TREE_CELL too small for LEAF_RADIUS");

const fn mix(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

pub const fn hash(seed: u32, x: i32, z: i32) -> u64 {
    let h = mix(seed as u64);
    let h = mix(h ^ x as u32 as u64);
    mix(h ^ z as u32 as u64)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeCandidate {
    pub x: i32,
    pub z: i32,
    pub trunk_height: i32,
}

pub const fn candidate(
    seed: u32,
    cell_x: i32,
    cell_z: i32,
) -> Option<TreeCandidate> {
    let h = hash(seed, cell_x, cell_z);
    let offset_x = (h & 0xFF) as i32 % OFFSET_RANGE;
    let offset_z = ((h >> 8) & 0xFF) as i32 % OFFSET_RANGE;
    let roll = ((h >> 16) & 0xFFFF) % 100;
    let height = ((h >> 32) & 0xFF) as i32 % (TRUNK_MAX - TRUNK_MIN + 1);

    if roll >= TREE_CHANCE {
        return None;
    }
    let x = cell_x * TREE_CELL + LEAF_RADIUS + offset_x;
    let z = cell_z * TREE_CELL + LEAF_RADIUS + offset_z;
    let clear = SPAWN_CLEAR_RADIUS + LEAF_RADIUS;
    if x.abs() <= clear && z.abs() <= clear {
        return None;
    }
    Some(TreeCandidate { x, z, trunk_height: TRUNK_MIN + height })
}

pub const fn cells_reaching(
    min: i32,
    max: i32,
) -> std::ops::RangeInclusive<i32> {
    (min - LEAF_RADIUS).div_euclid(TREE_CELL)
        ..=(max + LEAF_RADIUS).div_euclid(TREE_CELL)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreePart {
    Log,
    Leaves,
}

pub fn shape(trunk_height: i32) -> Vec<((i32, i32, i32), TreePart)> {
    let top = trunk_height - 1;
    let mut blocks: Vec<_> =
        (0..trunk_height).map(|y| ((0, y, 0), TreePart::Log)).collect();

    let layers = [
        (top - 2, LEAF_RADIUS),
        (top - 1, LEAF_RADIUS),
        (top, 1),
        (top + 1, 0),
    ];
    for (y, radius) in layers {
        for dx in -radius..=radius {
            for dz in -radius..=radius {
                let corner =
                    radius != 0 && dx.abs() == radius && dz.abs() == radius;
                let is_trunk = dx == 0 && dz == 0 && y <= top;
                if !corner && !is_trunk {
                    blocks.push(((dx, y, dz), TreePart::Leaves));
                }
            }
        }
    }
    blocks
}
