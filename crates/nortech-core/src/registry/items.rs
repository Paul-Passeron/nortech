use std::num::NonZeroU32;

use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    registry::{
        Registry, RegistryId, RegistryObject, tiers::TierId,
        tool_kinds::ToolKindId,
    },
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ItemId(pub(crate) u16);

const DEFAULT_DEFAULT_STACK_SIZE_U32: u32 = 64;
pub const DEFAULT_DEFAULT_STACK_SIZE: NonZeroU32 =
    NonZeroU32::new(DEFAULT_DEFAULT_STACK_SIZE_U32).unwrap();

const fn get_default_stack_size() -> NonZeroU32 {
    DEFAULT_DEFAULT_STACK_SIZE
}

const fn get_default_speed_multiplier() -> f32 {
    1.0
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawItemDef {
    pub name: String,

    #[serde(default = "get_default_stack_size")]
    pub default_stack_size: NonZeroU32,

    // Block name, as it has to be serialized / deserialized and the block id
    // needs the registry. Should I fix that? Seems to me it would make parsing
    // the ron file a pain in the ass...
    #[serde(default)]
    pub block: Option<String>,

    pub texture: String,

    #[serde(default)]
    pub fuel: Option<NonZeroU32>,

    #[serde(default)]
    pub tool_kind: Option<String>,

    #[serde(default = "get_default_speed_multiplier")]
    pub speed_multiplier: f32,

    pub tier: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemDef {
    pub name: String,
    pub default_stack_size: NonZeroU32,
    pub block: Option<BlockId>,
    pub texture: String,
    pub fuel: Option<NonZeroU32>,
    pub tool_kind: Option<ToolKindId>,
    pub speed_multiplier: f32,
    pub tier: Option<TierId>,
}

impl RegistryId for ItemId {
    fn from_index(index: usize) -> Option<Self> {
        Some(Self(index.try_into().ok()?))
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

impl RegistryObject for ItemDef {
    type Id = ItemId;

    fn name(&self) -> &str {
        &self.name
    }
}

impl RegistryObject for RawItemDef {
    type Id = ItemId;

    fn name(&self) -> &str {
        &self.name
    }
}

pub type ItemRegistry = Registry<ItemDef>;
pub type RawItemRegistry = Registry<RawItemDef>;
