use serde::{Deserialize, Serialize};

use crate::registry::items::ItemId;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawSmeltingRecipe {
    pub name: String,
    pub input: String,
    pub output: String,
    pub processing_time: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmeltingRecipe {
    pub name: String,
    pub input: ItemId,
    pub output: ItemId,
    pub processing_time: u16,
}
