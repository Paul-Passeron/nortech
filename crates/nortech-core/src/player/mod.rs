#[cfg(test)]
mod test;

mod collision;
mod movement;

pub use collision::*;
pub use movement::*;
use serde::{Deserialize, Serialize};

use crate::items::Inventory;

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Serialize,
    Deserialize,
)]
pub struct PlayerId(pub u32);

pub const PLAYER_HEIGHT: f32 = 1.8;

pub const PLAYER_EYE_HEIGHT: f32 = 1.7;

pub const PLAYER_WIDTH: f32 = 0.6;

pub fn default_player_inventory() -> Inventory {
    Inventory::new(8)
}
