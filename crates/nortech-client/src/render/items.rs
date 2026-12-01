use std::collections::HashMap;

use bevy::{asset::AssetPath, prelude::*};
use const_format::concatcp;
use nortech_core::registry::items::ItemId;

use crate::{logging::Logger, registry::ItemRegistryRes};

type Img = Handle<Image>;

#[derive(Debug, Resource)]
pub struct ItemTextures {
    missing: Img,
    map: HashMap<ItemId, Img>,
}

impl ItemTextures {
    pub fn new(missing: Img) -> Self {
        Self { missing, map: HashMap::new() }
    }

    pub fn insert_item(&mut self, item: ItemId, texture: Img) {
        self.map.insert(item, texture);
    }

    pub fn get(&self, item: ItemId) -> Img {
        self.map.get(&item).cloned().unwrap_or_else(|| self.missing.clone())
    }
}

pub struct ItemTexturesPlugin;

impl ItemTexturesPlugin {
    const TEXTURES_DIR: &str = "textures/items";
    const MISSING_TEXTURE: &str =
        concatcp!(ItemTexturesPlugin::TEXTURES_DIR, "/missing.png");

    fn get_empty_textures(assets: &AssetServer) -> ItemTextures {
        let missing: Handle<Image> = assets.load(Self::MISSING_TEXTURE);
        ItemTextures::new(missing)
    }

    fn insert_empty_textures(mut commands: Commands, assets: Res<AssetServer>) {
        let textures = Self::get_empty_textures(&assets);
        commands.insert_resource(textures);
    }

    fn rebuild_item_textures(
        mut commands: Commands,
        registry: Res<ItemRegistryRes>,
        assets: Res<AssetServer>,
        logger: Res<Logger>,
    ) {
        logger.warn("rebuilding item textures...");
        let mut textures = Self::get_empty_textures(&assets);

        for (item, def) in registry.iter() {
            let path: AssetPath<'_> = def.texture.clone().into();
            if !path.path().exists() {
                logger.error(format!("Coult not load item `{}`'s texture at `{}` as it doesn't exist", def.name, def.texture));
                continue;
            }
            let texture: Handle<Image> = assets.load(&def.texture);
            textures.insert_item(item, texture);
        }

        commands.remove_resource::<ItemTextures>();
        commands.insert_resource(textures);

        logger.warn(format!(
            "rebuilt item textures ({} textures loaded)",
            registry.len() + 1
        ));
    }
}

impl Plugin for ItemTexturesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::insert_empty_textures).add_systems(
            Update,
            Self::rebuild_item_textures
                .run_if(resource_changed::<ItemRegistryRes>),
        );
    }
}
