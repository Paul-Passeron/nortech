use std::collections::HashMap;

use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use const_format::concatcp;
use nortech_core::registry::items::ItemId;

use crate::{
    logging::Logger, registry::ItemRegistryRes, render::textures::asset_path,
};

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
        concatcp!("nortech:", ItemTexturesPlugin::TEXTURES_DIR, "/missing.png");

    fn load(assets: &AssetServer, path: &str) -> Img {
        assets
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(asset_path(path))
    }

    fn get_empty_textures(assets: &AssetServer) -> ItemTextures {
        let missing = Self::load(assets, Self::MISSING_TEXTURE);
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
            // TODO: validate textures in a way that is consistent with bevy
            // asset loading
            let texture = Self::load(&assets, &def.texture);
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
