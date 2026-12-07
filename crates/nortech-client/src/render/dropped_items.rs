use std::f32::consts::TAU;

use bevy::{
    light::NotShadowCaster, platform::collections::HashMap, prelude::*,
};
use nortech_core::registry::items::ItemId;

use crate::{
    dropped_items::DroppedItem, player::movement::FlyCamera,
    render::items::ItemTextures, sets::ClientSet,
};

pub struct DroppedItemRenderPlugin;

#[derive(Component)]
struct ItemSprite {
    phase: f32,
}

#[derive(Component)]
struct ItemSpriteEntity(Entity);

#[derive(Resource)]
struct BillboardMesh(Handle<Mesh>);

#[derive(Default, Resource)]
struct BillboardMaterials(HashMap<ItemId, Handle<StandardMaterial>>);

impl DroppedItemRenderPlugin {
    const SIZE: f32 = 0.5;
    const BOB_HEIGHT: f32 = 0.1;
    const BOB_PERIOD_SECS: f32 = 2.0;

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

    fn assign_materials(
        mut commands: Commands,
        mesh: Res<BillboardMesh>,
        textures: Res<ItemTextures>,
        mut cache: ResMut<BillboardMaterials>,
        mut materials: ResMut<Assets<StandardMaterial>>,
        changed: Query<
            (Entity, &DroppedItem, Option<&ItemSpriteEntity>),
            Changed<DroppedItem>,
        >,
        all: Query<(Entity, &DroppedItem, Option<&ItemSpriteEntity>)>,
    ) {
        let rebuild = textures.is_changed();
        if rebuild {
            for (_, handle) in cache.0.drain() {
                materials.remove(&handle);
            }
        }
        let items: Vec<_> = if rebuild {
            all.iter().collect()
        } else {
            changed.iter().collect()
        };
        for (entity, item, sprite) in items {
            let material = MeshMaterial3d(Self::material(
                item.stack.item.id,
                &mut cache,
                &mut materials,
                &textures,
            ));
            if let Some(sprite) = sprite {
                commands.entity(sprite.0).insert(material);
                continue;
            }
            let sprite = commands
                .spawn((
                    ItemSprite { phase: Self::phase_of(item) },
                    Mesh3d(mesh.0.clone()),
                    material,
                    NotShadowCaster,
                    Transform::default(),
                    ChildOf(entity),
                ))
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
        mut items: Query<
            &mut Transform,
            (With<ItemSprite>, Without<FlyCamera>),
        >,
    ) {
        let rotation = camera.rotation;
        for mut transform in &mut items {
            transform.rotation = rotation;
        }
    }
}

impl Plugin for DroppedItemRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<BillboardMaterials>()
            .add_systems(Startup, Self::create_mesh)
            .add_systems(
                Update,
                (Self::assign_materials, Self::bob, Self::face_camera)
                    .in_set(ClientSet::Render),
            );
    }
}
