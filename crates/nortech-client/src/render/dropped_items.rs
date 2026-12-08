use std::f32::consts::TAU;

use bevy::{
    light::NotShadowCaster, platform::collections::HashMap, prelude::*,
};
use nortech_core::{
    BlockId, meshing::build_block_mesh, registry::items::ItemId,
};

use crate::{
    dropped_items::DroppedItem,
    player::movement::FlyCamera,
    registry::ItemRegistryRes,
    render::{
        chunk::ChunkMaterialHandle, items::ItemTextures,
        mesh::mesh_data_to_bevy, textures::BlockTexturesRes,
    },
    sets::ClientSet,
};

pub struct DroppedItemRenderPlugin;

type BillboardFilter =
    (With<ItemSprite>, Without<ItemBlock>, Without<FlyCamera>);

#[derive(Component)]
struct ItemSprite {
    phase: f32,
}

#[derive(Component)]
struct ItemSpriteEntity(Entity);

#[derive(Component)]
struct ItemBlock;

#[derive(Resource)]
struct BillboardMesh(Handle<Mesh>);

#[derive(Default, Resource)]
struct BillboardMaterials(HashMap<ItemId, Handle<StandardMaterial>>);

#[derive(Default, Resource)]
struct BlockItemMeshes(HashMap<BlockId, Option<Handle<Mesh>>>);

impl DroppedItemRenderPlugin {
    const SIZE: f32 = 0.5;
    const BOB_HEIGHT: f32 = 0.1;
    const BOB_PERIOD_SECS: f32 = 2.0;
    const BLOCK_SIZE: f32 = 0.3;
    const SPIN_PERIOD_SECS: f32 = 4.0;

    fn phase_of(item: &DroppedItem) -> f32 {
        const GOLDEN: f32 = 0.618_034;
        (item.id.0 as f32 * GOLDEN).fract() * TAU
    }

    fn create_mesh(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
        let mesh = meshes.add(Rectangle::new(Self::SIZE, Self::SIZE));
        commands.insert_resource(BillboardMesh(mesh));
    }

    fn material(
        item: ItemId,
        cache: &mut BillboardMaterials,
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
                    unlit: true,
                    ..default()
                })
            })
            .clone()
    }

    /// Mesh of `block` as a cube of `BLOCK_SIZE` centred on the origin.
    fn block_mesh(
        block: BlockId,
        cache: &mut BlockItemMeshes,
        meshes: &mut Assets<Mesh>,
        textures: &BlockTexturesRes,
    ) -> Option<Handle<Mesh>> {
        cache
            .0
            .entry(block)
            .or_insert_with(|| {
                let data = build_block_mesh(textures, block)?;
                Some(
                    meshes.add(
                        mesh_data_to_bevy(&data)
                            .translated_by(Vec3::splat(-0.5))
                            .scaled_by(Vec3::splat(Self::BLOCK_SIZE)),
                    ),
                )
            })
            .clone()
    }

    #[allow(clippy::too_many_arguments)]
    fn assign_materials(
        mut commands: Commands,
        mesh: Res<BillboardMesh>,
        textures: Res<ItemTextures>,
        items_registry: Res<ItemRegistryRes>,
        block_textures: Res<BlockTexturesRes>,
        chunk_material: Option<Res<ChunkMaterialHandle>>,
        mut cache: ResMut<BillboardMaterials>,
        mut block_meshes: ResMut<BlockItemMeshes>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        mut meshes: ResMut<Assets<Mesh>>,
        changed: Query<
            (Entity, &DroppedItem, Option<&ItemSpriteEntity>),
            Changed<DroppedItem>,
        >,
        all: Query<(Entity, &DroppedItem, Option<&ItemSpriteEntity>)>,
    ) {
        if textures.is_changed() {
            for (_, handle) in cache.0.drain() {
                materials.remove(&handle);
            }
        }
        if block_textures.is_changed() {
            for handle in block_meshes.0.drain().filter_map(|(_, h)| h) {
                meshes.remove(&handle);
            }
        }
        let rebuild = textures.is_changed()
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
            let sprite = (
                ItemSprite { phase: Self::phase_of(item) },
                NotShadowCaster,
                Transform::default(),
                ChildOf(entity),
            );
            let block = items_registry
                .get_from_id(item.stack.item.id)
                .and_then(|def| def.block)
                .zip(chunk_material.as_ref())
                .and_then(|(block, material)| {
                    let mesh = Self::block_mesh(
                        block,
                        &mut block_meshes,
                        &mut meshes,
                        &block_textures,
                    )?;
                    Some((mesh, material.0.clone()))
                });
            let sprite = if let Some((mesh, material)) = block {
                commands.spawn((
                    sprite,
                    ItemBlock,
                    Mesh3d(mesh),
                    MeshMaterial3d(material),
                ))
            } else {
                let material = MeshMaterial3d(Self::material(
                    item.stack.item.id,
                    &mut cache,
                    &mut materials,
                    &textures,
                ));
                commands.spawn((sprite, Mesh3d(mesh.0.clone()), material))
            }
            .id();
            commands
                .entity(entity)
                .insert((ItemSpriteEntity(sprite), Visibility::default()));
        }
    }

    fn bob(time: Res<Time>, mut sprites: Query<(&ItemSprite, &mut Transform)>) {
        let t = time.elapsed_secs() * TAU / Self::BOB_PERIOD_SECS;
        for (sprite, mut transform) in &mut sprites {
            let wave = 0.5f32.mul_add((t + sprite.phase).sin(), 0.5);
            transform.translation.y = Self::BOB_HEIGHT * wave;
        }
    }

    fn face_camera(
        camera: Single<&Transform, With<FlyCamera>>,
        mut items: Query<&mut Transform, BillboardFilter>,
    ) {
        let rotation = camera.rotation;
        for mut transform in &mut items {
            transform.rotation = rotation;
        }
    }

    fn spin(
        time: Res<Time>,
        mut blocks: Query<(&ItemSprite, &mut Transform), With<ItemBlock>>,
    ) {
        let t = time.elapsed_secs() * TAU / Self::SPIN_PERIOD_SECS;
        for (sprite, mut transform) in &mut blocks {
            transform.rotation = Quat::from_rotation_y(t + sprite.phase);
        }
    }
}

impl Plugin for DroppedItemRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BillboardMaterials>()
            .init_resource::<BlockItemMeshes>()
            .add_systems(Startup, Self::create_mesh)
            .add_systems(
                Update,
                (
                    Self::assign_materials,
                    Self::bob,
                    Self::face_camera,
                    Self::spin,
                )
                    .in_set(ClientSet::Render),
            );
    }
}
