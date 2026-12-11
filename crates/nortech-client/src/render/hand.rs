use bevy::{
    light::NotShadowCaster, platform::collections::HashMap, prelude::*,
};
use nortech_core::{items::ItemStack, registry::items::ItemId};

use crate::{
    player::{
        Player,
        inventory::{InventoryComponent, PlayerInventoryState},
    },
    registry::ItemRegistryRes,
    render::{
        block_items::{BlockItemMeshes, block_mesh},
        chunk::ChunkMaterialHandle,
        items::ItemTextures,
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
};

pub struct HandPlugin;

#[derive(Component)]
struct Hand {
    shown: Option<ItemId>,
    held: Option<Entity>,
}

#[derive(Resource)]
struct HandAssets {
    sprite_mesh: Handle<Mesh>,
}

#[derive(Default, Resource)]
struct HeldSpriteMaterials(HashMap<ItemId, Handle<StandardMaterial>>);

impl HandPlugin {
    const ARM_OFFSET: Vec3 = Vec3::new(0.32, -0.28, -0.32);
    const ARM_SIZE: Vec3 = Vec3::new(0.1, 0.1, 0.3);
    const ITEM_OFFSET: Vec3 = Vec3::new(0.0, 0.1, -0.15);
    const BLOCK_SIZE: f32 = 0.16;
    const SPRITE_SIZE: f32 = 0.28;

    fn create_assets(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
        let sprite_mesh = meshes.add(Rectangle::new(1.0, 1.0));
        commands.insert_resource(HandAssets { sprite_mesh });
    }

    fn spawn_hand(
        add: On<Add<Player>>,
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        let arm = (
            Hand { shown: None, held: None },
            Mesh3d(meshes.add(Cuboid::from_size(Self::ARM_SIZE))),
            MeshMaterial3d(materials.add(Color::srgb(0.87, 0.67, 0.53))),
            Transform::from_translation(Self::ARM_OFFSET)
                .with_rotation(Quat::from_euler(EulerRot::YXZ, 0.15, 0.1, 0.0)),
            NotShadowCaster,
        );
        commands.entity(add.entity).with_child(arm);
    }

    fn sprite_material(
        item: ItemId,
        cache: &mut HeldSpriteMaterials,
        materials: &mut Assets<StandardMaterial>,
        textures: &ItemTextures,
    ) -> Handle<StandardMaterial> {
        cache
            .0
            .entry(item)
            .or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color_texture: Some(textures.get(item)),
                    alpha_mode: AlphaMode::Mask(0.5),
                    cull_mode: None,
                    unlit: true,
                    ..default()
                })
            })
            .clone()
    }

    #[allow(clippy::too_many_arguments)]
    fn update_held_item(
        mut commands: Commands,
        assets: Res<HandAssets>,
        textures: Res<ItemTextures>,
        items_registry: Res<ItemRegistryRes>,
        block_textures: Res<BlockTexturesRes>,
        chunk_material: Option<Res<ChunkMaterialHandle>>,
        mut sprite_materials: ResMut<HeldSpriteMaterials>,
        mut block_meshes: ResMut<BlockItemMeshes>,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        player: Single<
            (&InventoryComponent, &PlayerInventoryState),
            With<Player>,
        >,
        hand: Single<(Entity, &mut Hand)>,
    ) {
        let (inventory, state) = *player;
        let (hand_entity, mut hand) = hand.into_inner();
        let item = inventory.get(state.selected_slot()).map(ItemStack::id);

        if textures.is_changed() {
            for (_, handle) in sprite_materials.0.drain() {
                materials.remove(&handle);
            }
        }
        let rebuild = textures.is_changed()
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

        let common = (NotShadowCaster, ChildOf(hand_entity));
        let held = if let Some((mesh, material)) = block {
            commands.spawn((
                common,
                Mesh3d(mesh),
                MeshMaterial3d(material),
                Transform::from_translation(Self::ITEM_OFFSET)
                    .with_rotation(Quat::from_rotation_y(0.6))
                    .with_scale(Vec3::splat(Self::BLOCK_SIZE)),
            ))
        } else {
            let material = Self::sprite_material(
                item,
                &mut sprite_materials,
                &mut materials,
                &textures,
            );
            commands.spawn((
                common,
                Mesh3d(assets.sprite_mesh.clone()),
                MeshMaterial3d(material),
                // Upright, turned edge-on-ish like a held tool.
                Transform::from_translation(Self::ITEM_OFFSET + Vec3::Y * 0.06)
                    .with_rotation(Quat::from_rotation_y(-1.2))
                    .with_scale(Vec3::splat(Self::SPRITE_SIZE)),
            ))
        }
        .id();
        hand.held = Some(held);
    }
}

impl Plugin for HandPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeldSpriteMaterials>()
            .init_resource::<BlockItemMeshes>()
            .add_systems(Startup, Self::create_assets)
            .add_systems(
                Update,
                Self::update_held_item
                    .run_if(resource_exists::<ItemTextures>)
                    .in_set(ClientSet::Render),
            )
            .add_observer(Self::spawn_hand);
    }
}
