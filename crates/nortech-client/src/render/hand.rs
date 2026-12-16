use std::f32::consts::PI;

use bevy::{
    camera::{RenderTarget, visibility::RenderLayers},
    light::NotShadowCaster,
    prelude::*,
    render::render_resource::{Extent3d, TextureFormat},
    window::{PrimaryWindow, WindowResized},
};
use nortech_core::{items::ItemStack, registry::items::ItemId};

use crate::{
    player::{
        Player,
        inventory::{InventoryComponent, PlayerInventoryState},
        movement::fly_projection,
    },
    registry::ItemRegistryRes,
    render::{
        block_items::{BlockItemMeshes, block_mesh},
        chunk::ChunkMaterialHandle,
        item_models::ItemModels,
        lighting::LightingPlugin,
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
};

pub struct HandPlugin;

pub const HAND_RENDER_LAYER: usize = 1;

#[derive(Resource)]
struct HandView(Handle<Image>);

#[derive(Component)]
struct Hand {
    shown: Option<ItemId>,
    held: Option<Entity>,
}

impl HandPlugin {
    const ARM_OFFSET: Vec3 = Vec3::new(0.32, -0.28, -0.32);
    const ARM_SIZE: Vec3 = Vec3::new(0.1, 0.1, 0.3);
    const ITEM_OFFSET: Vec3 = Vec3::new(0.0, 0.1, -0.15);
    const BLOCK_SIZE: f32 = 0.16;
    const SPRITE_SIZE: f32 = 0.4;
    const ITEM_TILT: f32 = 0.6;

    const fn layer() -> RenderLayers {
        RenderLayers::layer(HAND_RENDER_LAYER)
    }

    fn spawn_hand(
        add: On<Add<Player>>,
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut images: ResMut<Assets<Image>>,
        window: Single<&Window, With<PrimaryWindow>>,
    ) {
        let size = window.physical_size().max(UVec2::ONE);
        let view = images.add(Image::new_target_texture(
            size.x,
            size.y,
            TextureFormat::Bgra8UnormSrgb,
            None,
        ));
        commands.insert_resource(HandView(view.clone()));
        commands.spawn((
            ImageNode::new(view.clone()),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            // Under the rest of the UI.
            GlobalZIndex(i32::MIN),
            Pickable::IGNORE,
        ));

        let arm = (
            Hand { shown: None, held: None },
            Mesh3d(meshes.add(Cuboid::from_size(Self::ARM_SIZE))),
            MeshMaterial3d(materials.add(Color::srgb(0.87, 0.67, 0.53))),
            Transform::from_translation(Self::ARM_OFFSET)
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.15, 0.1, 0.0)),
            NotShadowCaster,
            Self::layer(),
        );
        let camera = (
            Camera3d::default(),
            Camera {
                order: -1,
                clear_color: ClearColorConfig::Custom(Color::NONE),
                ..default()
            },
            RenderTarget::from(view),
            LightingPlugin::EXPOSURE,
            LightingPlugin::TONEMAPPING,
            LightingPlugin::color_grading(),
            fly_projection(),
            Self::layer(),
        );
        commands.entity(add.entity).with_child(arm).with_child(camera);
    }

    #[allow(clippy::too_many_arguments)]
    fn update_held_item(
        mut commands: Commands,
        item_models: Res<ItemModels>,
        items_registry: Res<ItemRegistryRes>,
        block_textures: Res<BlockTexturesRes>,
        chunk_material: Option<Res<ChunkMaterialHandle>>,
        mut block_meshes: ResMut<BlockItemMeshes>,
        mut meshes: ResMut<Assets<Mesh>>,
        player: Single<
            (&InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
        hand: Single<(Entity, &mut Hand)>,
    ) {
        let (inventory, state) = *player;
        let (hand_entity, mut hand) = hand.into_inner();
        let item = inventory.get(state.selected_slot()).map(ItemStack::id);

        let rebuild = item_models.is_changed()
            || items_registry.is_changed()
            || block_textures.is_changed()
            || chunk_material.as_ref().is_some_and(DetectChanges::is_changed);
        if !rebuild && item == hand.shown {
            return;
        }

        if let Some(old) = hand.held.take() {
            commands.entity(old).despawn();
        }
        hand.shown = item;
        let Some(item) = item else {
            return;
        };

        let block = items_registry
            .get_from_id(item)
            .and_then(|def| def.block)
            .zip(chunk_material.as_ref())
            .and_then(|(block, material)| {
                let mesh = block_mesh(
                    block,
                    &mut block_meshes,
                    &mut meshes,
                    &block_textures,
                )?;
                Some((mesh, material.0.clone()))
            });

        let common = (NotShadowCaster, Self::layer(), ChildOf(hand_entity));
        let held = if let Some((mesh, material)) = block {
            commands.spawn((
                common,
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(Self::ITEM_OFFSET)
                    .with_rotation(Quat::from_rotation_y(0.6))
                    .with_scale(Vec3::splat(Self::BLOCK_SIZE)),
            ))
        } else if let Some(model) = item_models.get(item) {
            // Turned past edge-on so the tool head points away from the
            // player (we see the back face, which mirrors the texture).
            commands.spawn((
                common,
                Mesh3d(model.mesh.clone()),
                MeshMaterial3d(model.material.clone()),
                Transform::from_translation(Self::ITEM_OFFSET + Vec3::Y * 0.06)
                    .with_rotation(
                        Quat::from_rotation_y(PI - 1.2)
                            * Quat::from_rotation_z(Self::ITEM_TILT),
                    )
                    .with_scale(Vec3::splat(Self::SPRITE_SIZE)),
            ))
        } else {
            return;
        }
        .id();
        hand.held = Some(held);
    }
}

impl HandPlugin {
    fn resize_view(
        mut resized: MessageReader<WindowResized>,
        window: Single<&Window, With<PrimaryWindow>>,
        view: Res<HandView>,
        mut images: ResMut<Assets<Image>>,
    ) {
        if resized.read().last().is_none() {
            return;
        }
        let size = window.physical_size().max(UVec2::ONE);
        if let Some(mut image) = images.get_mut(&view.0) {
            image.resize(Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            });
        }
    }
}

impl Plugin for HandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockItemMeshes>()
            .add_systems(
                Update,
                (
                    Self::update_held_item,
                    Self::resize_view.run_if(resource_exists::<HandView>),
                )
                    .in_set(ClientSet::Render),
            )
            .add_observer(Self::spawn_hand);
    }
}
