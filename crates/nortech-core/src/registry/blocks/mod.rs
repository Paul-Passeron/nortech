use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    entities::BlockEntity,
    registry::{
        Registry, RegistryId, RegistryObject,
        entities::{BlockEntityTypeId, BlockEntityTypeRegistry},
        items::ItemId,
        tiers::TierId,
        tool_kinds::ToolKindId,
    },
};

#[cfg(test)]
mod test;

const fn default_solid() -> bool {
    true
}

const fn default_seethrough() -> bool {
    false
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RawBlockDef {
    pub name: String,

    #[serde(default = "default_solid")]
    pub solid: bool,

    #[serde(default = "default_seethrough")]
    pub seethrough: bool,

    // TODO: Maybe have the texture be a path to the actual texture, the atlas
    // being stitched dynamically and resolved that way
    /// `None` for blocks that are never rendered, like air.

    #[serde(default)]
    pub texture: Option<String>,

    #[serde(default)]
    pub item: Option<String>,

    pub entity: Option<String>,

    pub hardness: Option<f32>,

    #[serde(default)]
    pub tool: Option<String>,

    #[serde(default)]
    pub tier: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDef {
    pub name: String,
    pub solid: bool,
    pub seethrough: bool,
    pub texture: Option<String>,
    pub item: Option<ItemId>,
    pub entity: Option<BlockEntityTypeId>,
    pub hardness: Option<f32>,
    pub tool: Option<ToolKindId>,
    pub tier: Option<TierId>,
}

impl RegistryId for BlockId {
    fn from_index(index: usize) -> Option<Self> {
        u16::try_from(index).ok().map(Self)
    }

    fn index(self) -> usize {
        usize::from(self.0)
    }
}

impl RegistryObject for BlockDef {
    type Id = BlockId;

    fn name(&self) -> &str {
        &self.name
    }
}

impl RegistryObject for RawBlockDef {
    type Id = BlockId;

    fn name(&self) -> &str {
        &self.name
    }
}

/// Name of the block that is always registered first, with id `BlockId::AIR`.
pub const AIR_NAME: &str = "air";

impl RawBlockDef {
    pub fn air() -> Self {
        Self {
            name: AIR_NAME.into(),
            solid: false,
            seethrough: true,
            texture: None,
            item: None,
            entity: None,
            hardness: None,
            tool: None,
            tier: None,
        }
    }
}

impl BlockDef {
    pub fn air() -> Self {
        Self {
            name: AIR_NAME.into(),
            solid: false,
            seethrough: true,
            texture: None,
            item: None,
            entity: None,
            hardness: None,
            tool: None,
            tier: None,
        }
    }
}

/// Registry containing only `air`, so it gets id `BlockId::AIR`.
fn registry_with_air<T: RegistryObject<Id = BlockId>>(air: T) -> Registry<T> {
    let mut registry = Registry::new();
    let id = registry
        .insert(air)
        .unwrap_or_else(|_| unreachable!("registry is empty"));
    debug_assert_eq!(id, BlockId::AIR);
    registry
}

impl RawBlockRegistry {
    /// Returns a raw registry containing only air.
    pub fn with_air() -> Self {
        registry_with_air(RawBlockDef::air())
    }
}

pub type BlockRegistry = Registry<BlockDef>;
pub type RawBlockRegistry = Registry<RawBlockDef>;

impl Default for BlockRegistry {
    fn default() -> Self {
        Self::with_test_blocks()
    }
}

impl BlockRegistry {
    /// Returns a registry containing only air.
    pub fn with_air() -> Self {
        registry_with_air(BlockDef::air())
    }

    /// Air, dirt, stone and grass. For tests and tools that need a few real
    /// blocks without loading a pack.
    pub fn with_test_blocks() -> Self {
        let mut this = Self::with_air();
        for (name, texture) in [
            ("dirt", "textures/blocks/dirt.png"),
            ("stone", "textures/blocks/stone.png"),
            ("grass", "textures/blocks/grass.png"),
        ] {
            this.insert(regular_block(name, texture))
                .unwrap_or_else(|_| unreachable!("names are distinct"));
        }
        this
    }

    /// Every block id, air included, in id order.
    pub fn get_all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.ids()
    }

    pub fn get_default_entity(
        &self,
        entities: &BlockEntityTypeRegistry,
        block: BlockId,
    ) -> Option<Box<dyn BlockEntity>> {
        let entity_kind = self.get_from_id(block)?.entity?;
        entities.create_from_id(entity_kind)
    }
}

fn regular_block(
    name: impl Into<String>,
    texture: impl Into<String>,
) -> BlockDef {
    BlockDef {
        name: name.into(),
        solid: true,
        seethrough: false,
        texture: Some(texture.into()),
        item: None,
        entity: None,
        hardness: Some(1.0),
        tool: None,
        tier: None,
    }
}
