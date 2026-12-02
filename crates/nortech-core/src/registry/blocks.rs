use serde::{Deserialize, Serialize};

use crate::{
    BlockId,
    entities::{BlockEntity, BlockEntityKind},
    registry::{DuplicateName, Registry, RegistryId, RegistryObject},
};

const fn default_solid() -> bool {
    true
}

// TOOD: When the game gets there, add more fields, like the hardness of
// the block, or if it drops or not, ...
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockDef {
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

    pub entity: Option<BlockEntityKind>,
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

    pub fn get_default_entity(&self, block: BlockId) -> Option<BlockEntity> {
        let entity_kind = self.registry().get_from_id(block)?.entity?;
        Some(entity_kind.get_default_state())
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

#[cfg(test)]
mod test {
    use super::*;
    use crate::registry::blocks::BlockRegistry;

    #[test]
    fn ids_follow_registration_order() {
        let registry = BlockRegistry::default();
        let names: Vec<_> =
            registry.iter().map(|(_, def)| def.name.as_str()).collect();
        assert_eq!(names, ["air", "dirt", "stone", "grass"]);
        for (id, def) in registry.iter() {
            assert_eq!(registry.0.get_id(&def.name), Some(id));
            assert_eq!(registry.0.get_from_id(id), Some(def));
        }
        assert_eq!(registry.0.get_id("air"), Some(BlockId::AIR));
    }

    #[test]
    fn duplicate_names_are_refused() {
        let mut registry = BlockRegistry::new();
        let stone = regular_block("stone", "a.png");
        assert!(registry.0.insert(stone.clone()).is_ok());
        assert_eq!(registry.0.insert(stone.clone()), Err(stone.clone()));

        let err = BlockRegistry::try_from(vec![stone.clone(), stone]);
        assert_eq!(err, Err(DuplicateName("stone".into())));
    }

    #[test]
    fn air_cannot_be_redefined() {
        let air = BlockDef {
            name: "air".into(),
            solid: true,
            texture: None,
            item: None,
            entity: None,
        };
        let err = BlockRegistry::try_from(vec![air]);
        assert_eq!(err, Err(DuplicateName("air".into())));
    }

    #[test]
    fn serialized_without_air() {
        let blocks: Vec<BlockDef> = BlockRegistry::default().into();
        assert!(blocks.iter().all(|def| def.name != "air"));
        assert_eq!(blocks.len(), 3);
    }

    #[test]
    fn serde_round_trip() {
        let registry = BlockRegistry::default();
        let bytes = bincode::serialize(&registry).unwrap();
        let back: BlockRegistry = bincode::deserialize(&bytes).unwrap();
        assert_eq!(back, registry);
    }

    #[test]
    fn unknown_names_and_ids() {
        let registry = BlockRegistry::default();
        assert_eq!(registry.0.get_id("nope"), None);
        assert_eq!(registry.0.get_from_id(BlockId(999)), None);
    }
}
