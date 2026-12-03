use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    entities::BlockEntity,
    registry::{
        DuplicateName, Registry, RegistryId, RegistryObject,
        entities::{BlockEntityTypeId, BlockEntityTypeRegistry},
        items::ItemId,
    },
};

#[cfg(test)]
mod test;

const fn default_solid() -> bool {
    true
}

#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct RawBlockDef {
    pub name: String,

    #[serde(default = "default_solid")]
    pub solid: bool,

    // TODO: Maybe have the texture be a path to the actual texture, the atlas
    // being stitched dynamically and resolved that way
    /// `None` for blocks that are never rendered, like air.

    #[serde(default)]
    pub texture: Option<String>,

    #[serde(default)]
    pub item: Option<String>,

    pub entity: Option<String>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDef {
    pub name: String,
    pub solid: bool,
    pub texture: Option<String>,
    pub item: Option<ItemId>,
    pub entity: Option<BlockEntityTypeId>,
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

/// Block registry. Air is always registered first, so its id is
/// `BlockId::AIR`.
///
/// Serialized as the list of blocks *without* air, which is the format of the
/// registry file. Deserializing adds air back first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<BlockDef>", into = "Vec<BlockDef>")]
pub struct BlockRegistry(pub(crate) Registry<BlockDef>);

impl TryFrom<Vec<BlockDef>> for BlockRegistry {
    type Error = DuplicateName;

    fn try_from(blocks: Vec<BlockDef>) -> Result<Self, Self::Error> {
        let mut this = Self::new();
        this.0.extend(blocks)?;
        Ok(this)
    }
}

impl From<BlockRegistry> for Vec<BlockDef> {
    fn from(registry: BlockRegistry) -> Self {
        // Air is added back by `BlockRegistry::new` when deserializing.
        Self::from(registry.0).into_iter().skip(1).collect()
    }
}

impl BlockRegistry {
    /// Returns a registry containing only air.
    pub fn new() -> Self {
        let mut this = Self(Registry::new());
        let air = BlockDef {
            name: "air".into(),
            solid: false,
            texture: None,
            item: None,
            entity: None,
        };
        let id = this.0.insert(air).unwrap();
        debug_assert_eq!(id, BlockId::AIR);
        this
    }

    pub const fn registry(&self) -> &Registry<BlockDef> {
        &self.0
    }

    pub const fn registry_mut(&mut self) -> &mut Registry<BlockDef> {
        &mut self.0
    }

    /// Every block id, air included, in id order.
    pub fn get_all_blocks(&self) -> impl Iterator<Item = BlockId> + '_ {
        self.0.ids()
    }

    /// Number of blocks registered, including air.
    pub const fn count(&self) -> usize {
        self.0.len()
    }

    /// Every block with its id, air included, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (BlockId, &BlockDef)> + '_ {
        self.0.iter()
    }

    pub fn get_default_entity(
        &self,
        entities: &BlockEntityTypeRegistry,
        block: BlockId,
    ) -> Option<Box<dyn BlockEntity>> {
        let entity_kind = self.registry().get_from_id(block)?.entity?;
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
        texture: Some(texture.into()),
        item: None,
        entity: None,
    }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        let mut this = Self::new();
        this.0
            .insert(regular_block("dirt", "textures/blocks/dirt.png"))
            .unwrap();
        this.0
            .insert(regular_block("stone", "textures/blocks/stone.png"))
            .unwrap();
        this.0
            .insert(regular_block("grass", "textures/blocks/grass.png"))
            .unwrap();
        this
    }
}
