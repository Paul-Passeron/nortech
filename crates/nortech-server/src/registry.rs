use std::{any::type_name, fs::read_to_string, path::Path};

use nortech_core::{
    entities::greeter::Greeter,
    registry::{
        DuplicateName, Registries, Registry, RegistryObject,
        blocks::{BlockDef, BlockRegistry, RawBlockDef},
        entities::{BlockEntityTypeEntry, BlockEntityTypeRegistry},
        items::{ItemDef, ItemRegistry, RawItemDef, RawItemRegistry},
    },
};
use ron::extensions::Extensions;

#[derive(Debug)]
pub enum RegistryError {
    Io(std::io::Error),
    Parse(ron::error::SpannedError),
    Unknown { registry: String, key: String },
    Duplicate { registry: String, key: String },
}

impl RegistryError {
    pub fn unknown<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Unknown { registry: type_name::<T>().into(), key: name.into() }
    }

    pub fn duplicate<T: RegistryObject>(name: impl Into<String>) -> Self {
        Self::Duplicate { registry: type_name::<T>().into(), key: name.into() }
    }
}

// TODO: This will be handled by a central registrar of some kind, so that the
// game, and potentially mods will be able to register their own entities, ...
pub fn get_default_entity_registry()
-> Result<BlockEntityTypeRegistry, RegistryError> {
    let mut entities = BlockEntityTypeRegistry::new();

    entities.insert_entity("greeter", Greeter).map_err(|err| {
        RegistryError::duplicate::<BlockEntityTypeEntry>(err.name)
    })?;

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

    let raw_items: RawItemRegistry =
        read_ron::<Vec<RawItemDef>>(items_path)?.try_into().map_err(
            |err: DuplicateName| RegistryError::duplicate::<RawItemDef>(err.0),
        )?;

    // This is fine because items have no hidden ids (unlike blocks, that have
    // AIR as a first element, always)

    let mut block_reg = BlockRegistry::new();
    let mut item_reg = ItemRegistry::new();
    let entities = get_default_entity_registry()?;

    for block in &blocks {
        let item = lookup_registry(&raw_items, block.item.as_deref())?;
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
            .map_err(|err| RegistryError::duplicate::<BlockDef>(err.name))?;
    }

    // Fine because item are iterated on in registration order. This means we
    // don't have to backpatch anything. This can change with changes to the
    // registry API.
    for (_, item) in raw_items.iter() {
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
            .map_err(|err| RegistryError::duplicate::<ItemDef>(err.name))?;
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
