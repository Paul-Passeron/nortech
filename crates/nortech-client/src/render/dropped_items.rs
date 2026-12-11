use std::f32::consts::TAU;

use bevy::{light::NotShadowCaster, prelude::*};

use crate::{
    dropped_items::DroppedItem,
    registry::ItemRegistryRes,
    render::{
        block_items::{BlockItemMeshes, block_mesh},
        chunk::ChunkMaterialHandle,
        item_models::ItemModels,
        textures::BlockTexturesRes,
    },
    sets::ClientSet,
};

pub struct DroppedItemRenderPlugin;

#[derive(Component)]
struct ItemSprite {
    phase: f32,
}

#[derive(Component)]
struct ItemSpriteEntity(Entity);

impl DroppedItemRenderPlugin {
    const ITEM_SIZE: f32 = 0.5;
    const BOB_HEIGHT: f32 = 0.1;
    const BOB_PERIOD_SECS: f32 = 2.0;
    const BLOCK_SIZE: f32 = 0.3;
    const SPIN_PERIOD_SECS: f32 = 4.0;

    fn phase_of(item: &DroppedItem) -> f32 {
        const GOLDEN: f32 = 0.618_034;
        (item.id.0 as f32 * GOLDEN).fract() * TAU
    }

    #[allow(clippy::too_many_arguments)]
    fn assign_materials(
        mut commands: Commands,
        item_models: Res<ItemModels>,
        items_registry: Res<ItemRegistryRes>,
        block_textures: Res<BlockTexturesRes>,
        chunk_material: Option<Res<ChunkMaterialHandle>>,
        mut block_meshes: ResMut<BlockItemMeshes>,
        mut meshes: ResMut<Assets<Mesh>>,
        changed: Query<
            (Entity, &DroppedItem, Option<&ItemSpriteEntity>),
            Changed<DroppedItem>,
        >,
        all: Query<(Entity, &DroppedItem, Option<&ItemSpriteEntity>)>,
    ) {
        if block_textures.is_changed() {
            for handle in block_meshes.drain().filter_map(|(_, h)| h) {
                meshes.remove(&handle);
            }
        }
        let rebuild = item_models.is_changed()
            || items_registry.is_changed()
            || block_textures.is_changed()
            || chunk_material.as_ref().is_some_and(DetectChanges::is_changed);
        let items: Vec<_> = if rebuild {
            all.iter().collect()
        } else {
            changed.iter().collect()
        };
        for (entity, item, sprite) in items {
            if let Some(sprite) = sprite {
                commands.entity(sprite.0).despawn();
            }
            commands
                .entity(entity)
                .remove::<ItemSpriteEntity>()
                .insert(Visibility::default());
            let item_id = item.stack.item.id;
            let block = items_registry
                .get_from_id(item_id)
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
            let sprite = |scale: f32| {
                (
                    ItemSprite { phase: Self::phase_of(item) },
                    NotShadowCaster,
                    Transform::from_scale(Vec3::splat(scale)),
                    ChildOf(entity),
                )
            };
            let sprite = if let Some((mesh, material)) = block {
                commands.spawn((
                    sprite(Self::BLOCK_SIZE),
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                ))
            } else if let Some(model) = item_models.get(item_id) {
                commands.spawn((
                    sprite(Self::ITEM_SIZE),
                    Mesh3d(model.mesh.clone()),
                    MeshMaterial3d(model.material.clone()),
                ))
            } else {
                // Texture not loaded yet: `ItemModels` changes once it is,
                // which rebuilds every dropped item.
                continue;
            }
            .id();
            commands.entity(entity).insert(ItemSpriteEntity(sprite));
        }
    }

    fn bob(time: Res<Time>, mut sprites: Query<(&ItemSprite, &mut Transform)>) {
        let t = time.elapsed_secs() * TAU / Self::BOB_PERIOD_SECS;
        for (sprite, mut transform) in &mut sprites {
            let wave = 0.5f32.mul_add((t + sprite.phase).sin(), 0.5);
            transform.translation.y = Self::BOB_HEIGHT * wave;
        }
    }

    fn spin(time: Res<Time>, mut blocks: Query<(&ItemSprite, &mut Transform)>) {
        let t = time.elapsed_secs() * TAU / Self::SPIN_PERIOD_SECS;
        for (sprite, mut transform) in &mut blocks {
            transform.rotation = Quat::from_rotation_y(t + sprite.phase);
        }
    }
}

impl Plugin for DroppedItemRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BlockItemMeshes>().add_systems(
            Update,
            (Self::assign_materials, Self::bob, Self::spin)
                .in_set(ClientSet::Render),
        );
    }
}
