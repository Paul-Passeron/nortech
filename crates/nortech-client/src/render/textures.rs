use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureViewDescriptor, TextureViewDimension,
    },
};
use nortech_core::{
    registry::blocks::BlockRegistry,
    textures::{BlockTextures, MISSING_TEXTURE_LAYER},
};

use crate::{
    logging::Logger,
    registry::BlockRegistryRes,
    render::{
        chunk::ChunkMaterialHandle,
        mesh::{ChunkMaterial, chunk_material},
    },
    world::WorldRes,
};

const MISSING_TEXTURE_PATH: &str = "nortech:textures/blocks/missing.png";

// The missing texture is loaded first, and `BlockTextures` numbers the other
// layers from 1.
const _: () = assert!(MISSING_TEXTURE_LAYER == 0);

#[derive(Deref, DerefMut, Resource)]
pub struct BlockTexturesRes(pub BlockTextures);

/// Images being loaded for the block texture array, in layer order.
#[derive(Resource)]
struct PendingBlockTextures(Vec<Handle<Image>>);

pub struct BlockTexturesPlugin;

/// Recomputes the texture layers from the registry and starts loading the
/// images. Chunk meshing pauses until `build_texture_array` is done, so no
/// mesh uses layers that don't match the texture array.
fn rebuild_block_textures(
    mut commands: Commands,
    registry: Res<BlockRegistryRes>,
    asset_server: Res<AssetServer>,
) {
    let textures = BlockTextures::from_registry(&registry);
    let handles = std::iter::once(MISSING_TEXTURE_PATH)
        .chain(textures.layer_paths().iter().map(String::as_str))
        .map(|path| asset_server.load(asset_path(path)))
        .collect();

    commands.insert_resource(BlockTexturesRes(textures));
    commands.remove_resource::<ChunkMaterialHandle>();
    commands.insert_resource(PendingBlockTextures(handles));
}

/// Once every image is loaded (or failed to), stacks them into the texture
/// array and creates the chunk material. Textures that failed to load or
/// don't match the missing texture's size and format are replaced by the
/// missing texture.
fn build_texture_array(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ChunkMaterial>>,
    mut world: ResMut<WorldRes>,
    pending: Res<PendingBlockTextures>,
    logger: Res<Logger>,
) {
    let mut layers = Vec::with_capacity(pending.0.len());
    for handle in &pending.0 {
        if let Some(image) = images.get(handle) {
            layers.push(Some(image));
        } else if asset_server.load_state(handle).is_failed() {
            layers.push(None);
        } else {
            return; // Still loading, try again next frame.
        }
    }

    let Some(missing) = layers[0] else {
        panic!("could not load the missing texture `{MISSING_TEXTURE_PATH}`");
    };
    let (size, format) = (missing.size(), missing.texture_descriptor.format);

    let mut data = Vec::new();
    for (handle, layer) in pending.0.iter().zip(&layers) {
        let path = handle.path().map_or_default(ToString::to_string);
        let image = match layer {
            Some(image)
                if image.size() == size
                    && image.texture_descriptor.format == format =>
            {
                image
            }
            Some(_) => {
                logger.warn(format!(
                    "block texture `{path}` doesn't have the size and format \
                     of `{MISSING_TEXTURE_PATH}`, using the missing texture"
                ));
                missing
            }
            None => {
                logger.warn(format!(
                    "block texture `{path}` failed to load, using the missing \
                     texture"
                ));
                missing
            }
        };
        data.extend_from_slice(
            image.data.as_ref().expect("block textures keep their data"),
        );
    }
    let layer_count = layers.len() as u32;

    let mut array = Image::new(
        Extent3d {
            width: size.x,
            height: size.y,
            depth_or_array_layers: layer_count,
        },
        TextureDimension::D2,
        data,
        format,
        RenderAssetUsages::RENDER_WORLD,
    );
    array.sampler = ImageSampler::nearest();

    array.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });

    let material = materials.add(chunk_material(images.add(array)));
    commands.insert_resource(ChunkMaterialHandle(material));
    commands.remove_resource::<PendingBlockTextures>();

    // Chunks meshed before the rebuild use the old layers and material.
    let loaded: Vec<_> = world.world.chunks().map(|(pos, _)| pos).collect();
    world.chunks_to_mesh.extend(loaded);
}

impl Plugin for BlockTexturesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(BlockTexturesRes(BlockTextures::from_registry(
            &BlockRegistry::new(),
        )))
        .add_systems(
            Update,
            (
                rebuild_block_textures.run_if(
                    resource_changed::<BlockRegistryRes>
                        .and_then(not(resource_added::<BlockRegistryRes>)),
                ),
                build_texture_array
                    .run_if(resource_exists::<PendingBlockTextures>),
            )
                .chain(),
        );
    }
}

pub fn asset_path(texture: &str) -> String {
    texture.split_once(':').map_or_else(
        || texture.to_owned(),
        |(namespace, path)| format!("{namespace}://{path}"),
    )
}
