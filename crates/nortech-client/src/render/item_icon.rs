use bevy::{
    camera::{RenderTarget, ScalingMode, visibility::RenderLayers},
    prelude::*,
    render::{
        gpu_readback::{Readback, ReadbackComplete},
        render_resource::{TextureFormat, TextureUsages},
    },
};

use crate::{
    registry::ItemRegistryRes,
    render::{
        block_items::{BlockItemMeshes, block_mesh},
        chunk::ChunkMaterialHandle,
        items::ItemTextures,
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
};

pub struct ItemIconPlugin;

#[derive(Component)]
struct IconScene;

impl ItemIconPlugin {
    const ICON_SCENE_RENDER_LAYER: usize = 10;
    const ICON_SIZE: u32 = 64;
    const VIEW_SIZE: f32 = 1.7;
    const SPACING: f32 = 4.0;

    const fn layer() -> RenderLayers {
        RenderLayers::layer(Self::ICON_SCENE_RENDER_LAYER)
    }

    fn despawn_when_rendered(
        mesh: Entity,
    ) -> impl Fn(On<ReadbackComplete>, Commands) {
        move |event, mut commands| {
            if event.data.as_chunks::<4>().0.iter().any(|[_, _, _, a]| *a != 0)
            {
                commands.entity(mesh).try_despawn();
                commands.entity(event.entity).try_despawn();
            }
        }
    }

    fn spawn(mut commands: Commands) {
        commands.spawn((
            DirectionalLight { illuminance: 10_000.0, ..default() },
            Transform::from_xyz(-0.35, 1.0, 0.55)
                .looking_at(Vec3::ZERO, Vec3::Y),
            Self::layer(),
        ));
    }

    #[allow(clippy::too_many_arguments)]
    fn build_icons(
        mut commands: Commands,
        registry: Res<ItemRegistryRes>,
        block_textures: Res<BlockTexturesRes>,
        chunk_material: Res<ChunkMaterialHandle>,
        mut textures: ResMut<ItemTextures>,
        mut block_meshes: ResMut<BlockItemMeshes>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut images: ResMut<Assets<Image>>,
        old: Query<Entity, With<IconScene>>,
    ) {
        for entity in &old {
            commands.entity(entity).despawn();
        }
        let blocks =
            registry.iter().filter_map(|(item, def)| Some((item, def.block?)));
        for (i, (item, block)) in blocks.enumerate() {
            let Some(mesh) = block_mesh(
                block,
                &mut block_meshes,
                &mut meshes,
                &block_textures,
            ) else {
                continue;
            };
            let mut target = Image::new_target_texture(
                Self::ICON_SIZE,
                Self::ICON_SIZE,
                TextureFormat::Bgra8UnormSrgb,
                None,
            );
            target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
            let image = images.add(target);
            let center = Vec3::X * (i as f32 * Self::SPACING);
            let mesh = commands
                .spawn((
                    IconScene,
                    Mesh3d(mesh),
                    MeshMaterial3d(chunk_material.0.clone()),
                    Transform::from_translation(center),
                    Self::layer(),
                ))
                .id();
            commands
                .spawn((
                    IconScene,
                    Camera3d::default(),
                    Camera {
                        order: -1,
                        clear_color: ClearColorConfig::Custom(Color::NONE),
                        ..default()
                    },
                    RenderTarget::from(image.clone()),
                    Projection::Orthographic(OrthographicProjection {
                        scaling_mode: ScalingMode::Fixed {
                            width: Self::VIEW_SIZE,
                            height: Self::VIEW_SIZE,
                        },
                        ..OrthographicProjection::default_3d()
                    }),
                    AmbientLight {
                        color: Color::WHITE,
                        brightness: 400.0,
                        ..default()
                    },
                    Transform::from_translation(center + Vec3::ONE * 2.0)
                        .looking_at(center, Vec3::Y),
                    Self::layer(),
                    Readback::texture(image.clone()),
                ))
                .observe(Self::despawn_when_rendered(mesh));
            textures.insert_item(item, image);
        }
    }
}

impl Plugin for ItemIconPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::spawn).add_systems(
            Update,
            Self::build_icons
                .run_if(resource_exists::<ChunkMaterialHandle>)
                .run_if(resource_added::<ItemTextures>.or_else(
                    resource_exists_and_changed::<ChunkMaterialHandle>,
                ))
                .in_set(ClientSet::Render),
        );
    }
}
