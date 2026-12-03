use std::{
    any::type_name, collections::HashMap, fs::read_to_string, path::Path,
};

use nortech_core::{
    entities::greeter::Greeter,
    registry::{
        Registries, Registry, RegistryObject,
        blocks::{BlockDef, BlockRegistry, RawBlockDef},
        entities::BlockEntityTypeRegistry,
        items::{ItemDef, ItemId, ItemRegistry, RawItemDef},
    },
};
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Item(String),
    Block(String),
    BlockEntity(String),
    Unknown { registry: String, key: String },
}

impl RegistryError {
    pub fn unknown<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Unknown { registry: type_name::<T>().into(), key: name.into() }
    }
}

pub fn get_default_entity_registry()
-> Result<BlockEntityTypeRegistry, RegistryError> {
    let mut entities = BlockEntityTypeRegistry::new();

    entities
        .insert_entity("greeter", Greeter)
        .map_err(|err| RegistryError::BlockEntity(err.name))?;

    Ok(entities)
}

fn read_ron<T: for<'de> serde::Deserialize<'de>>(
    path: impl AsRef<Path>,
) -> Result<T, RegistryError> {
    let options = ron::Options::default()
        .with_default_extension(Extensions::IMPLICIT_SOME);
    let s = read_to_string(path).map_err(RegistryError::Io)?;
    options.from_str(&s).map_err(RegistryError::Parse)
}

pub fn get_linked_registries(
    blocks_path: impl AsRef<Path>,
    items_path: impl AsRef<Path>,
) -> Result<(Registries, BlockEntityTypeRegistry), RegistryError> {
    let blocks: Vec<RawBlockDef> = read_ron(blocks_path)?;

    let items: Vec<RawItemDef> = read_ron(items_path)?;

    // This is fine because items have no hidden ids (unlike blocks, that have
    // AIR as a first element, always)
    let item_map: HashMap<_, _> = items
        .iter()
        .enumerate()
        .map(|(i, def)| (&def.name, ItemId(i as u16)))
        .collect();

    let mut block_reg = BlockRegistry::new();
    let mut item_reg = ItemRegistry::new();
    let entities = get_default_entity_registry()?;

    for block in &blocks {
        let item = lookup_item_id(&item_map, block)?;
        let entity = lookup_registry(&entities, block.entity.as_deref())?;

        let block_def = BlockDef {
            name: block.name.clone(),
            solid: block.solid,
            texture: block.texture.clone(),
            item,
            entity,
        };

        block_reg
            .registry_mut()
            .insert(block_def)
            .map_err(|err| RegistryError::Block(err.name))?;
    }

    for item in &items {
        let block =
            lookup_registry(block_reg.registry(), item.block.as_deref())?;

        let item_def = ItemDef {
            name: item.name.clone(),
            default_stack_size: item.default_stack_size,
            block,
            texture: item.texture.clone(),
        };

        item_reg
            .insert(item_def)
            .map_err(|err| RegistryError::Item(err.name))?;
    }

    Ok((Registries { blocks: block_reg, items: item_reg }, entities))
}

fn lookup_registry<T: RegistryObject>(
    r: &Registry<T>,
    query: Option<&str>,
) -> Result<Option<T::Id>, RegistryError> {
    let Some(name) = query else {
        return Ok(None);
    };
    let Some(id) = r.get_id(name) else {
        return Err(RegistryError::unknown::<T>(name));
    };
    Ok(Some(id))
}

fn lookup_item_id(
    item_map: &HashMap<&String, ItemId>,
    block: &RawBlockDef,
) -> Result<Option<ItemId>, RegistryError> {
    let Some(name) = block.item.as_ref() else {
        return Ok(None);
    };
    let Some(id) = item_map.get(name) else {
        return Err(RegistryError::unknown::<ItemDef>(name.clone()));
    };
    Ok(Some(*id))
}
