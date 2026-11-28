// Unused but the idea was cool I thought, so keeping this here...
// This canbe repurposed into a hash map for which keys are computed
// from the values

use std::{borrow::Borrow, collections::HashSet, hash::Hash};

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

pub struct HashWrapper<T: RegistryObject>(T, u32);

impl<T: RegistryObject> PartialEq for HashWrapper<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0.name() == other.0.name()
    }
}

impl<T: RegistryObject> Eq for HashWrapper<T> {}

impl<T: RegistryObject> Hash for HashWrapper<T> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.name().hash(state);
    }
}

impl<T: RegistryObject> Borrow<str> for HashWrapper<T> {
    fn borrow(&self) -> &str {
        self.0.name()
    }
}

pub struct HashRegistry<T: RegistryObject> {
    set: HashSet<HashWrapper<T>>,
}

impl<T: RegistryObject> HashRegistry<T> {
    pub fn new() -> Self {
        Self { set: HashSet::new() }
    }

    pub fn get(&self, key: &str) -> Option<&T> {
        self.set.get(key).map(|wrapped| &wrapped.0)
    }

    pub fn get_id(&self, key: &str) -> Option<u32> {
        self.set.get(key).map(|wrapped| wrapped.1)
    }

    pub fn insert(&mut self, value: T, id: u32) -> Option<T> {
        let old_value = self.set.take(value.name()).map(|wrapped| wrapped.0);
        self.set.insert(HashWrapper(value, id));
        return old_value;
    }
}

impl<T: RegistryObject> Default for HashRegistry<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct Registry<T: RegistryObject> {
    next_id: u32,
    items: HashRegistry<T>,
}

impl<T: RegistryObject> Registry<T> {
    pub fn new() -> Self {
        Self { items: HashRegistry::new(), next_id: 0 }
    }

    pub fn insert(&mut self, value: T) -> Result<u32, T> {
        // TODO: Have value be independent from length of set
        let id = self.next_id;
        if self.items.get(value.name()).is_some() {
            return Err(value);
        }
        let _ = self.items.insert(value, id);
        self.next_id += 1;
        Ok(id)
    }

    pub fn get(&self, name: &str) -> Option<&T> {
        self.items.get(name)
    }

    pub fn get_id(&self, name: &str) -> Option<u32> {
        self.items.get_id(name)
    }
}

impl<T: RegistryObject> Default for Registry<T> {
    fn default() -> Self {
        Self::new()
    }
}
