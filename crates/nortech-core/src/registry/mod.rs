use std::{collections::HashMap, hash::Hash};

use crate::BlockId;

// TOOD: When the game gets there, add more fields, like the hardness of
// the block, or if it drops or not, ...
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct BlockDef {
    pub name: String,
    pub solid: bool,

    // TODO: Maybe have the texture be a path to the actual texture, the atlas
    // being stitched dynamically and resolved that way
    pub texture: u32,
}

pub trait RegistryObject {
    fn name(&self) -> &str;
}

impl RegistryObject for BlockDef {
    fn name(&self) -> &str {
        &self.name
    }
}

pub struct Registry<T: RegistryObject> {
    items: Vec<T>,
    name_to_id: HashMap<String, u32>,
}

impl<T: RegistryObject> Registry<T> {
    pub fn new() -> Self {
        Self { items: Vec::new(), name_to_id: HashMap::new() }
    }

    pub fn insert(&mut self, value: T) -> Result<u32, T> {
        let id = self.items.len() as u32;
        let name = value.name();
        if self.name_to_id.contains_key(name) {
            return Err(value);
        }
        self.name_to_id.insert(name.to_owned(), id);
        self.items.push(value);
        Ok(id)
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        let id = self.get_id(name)?;
        self.get_from_id(id)
    }

    pub fn get_from_id(&self, id: u32) -> Option<&T> {
        self.items.get(id as usize)
    }

    pub fn get_id(&self, name: &str) -> Option<u32> {
        self.name_to_id.get(name).copied()
    }
}

impl<T: RegistryObject> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct BlockRegistry(Registry<BlockDef>);

impl BlockRegistry {
    pub fn empty() -> Self {
        Self(Registry::new())
    }

    pub fn insert(&mut self, value: BlockDef) -> Result<BlockId, BlockDef> {
        Ok(BlockId(self.0.insert(value)? as u16 + 1))
    }

    pub fn get(&self, name: &str) -> Option<&BlockDef> {
        self.0.get(name)
    }

    pub fn get_from_id(&self, id: BlockId) -> Option<&BlockDef> {
        self.0.get_from_id((id.0 - 1) as u32)
    }

    pub fn get_id(&self, name: &str) -> Option<BlockId> {
        Some(BlockId((self.0.get_id(name)? + 1) as u16))
    }
}

impl Default for BlockRegistry {
    fn default() -> Self {
        let mut this = Self::empty();
        this.insert(BlockDef {
            name: "dirt".to_owned(),
            solid: true,
            texture: 0,
        })
        .unwrap();
        this.insert(BlockDef {
            name: "stone".to_owned(),
            solid: true,
            texture: 1,
        })
        .unwrap();
        this.insert(BlockDef {
            name: "grass".to_owned(),
            solid: true,
            texture: 2,
        })
        .unwrap();
        this
    }
}
