use bevy::{
    light::NotShadowCaster, platform::collections::HashMap, prelude::*,
};
use nortech_core::registry::items::ItemId;

use crate::{
    dropped_items::DroppedItem, player::movement::FlyCamera,
    render::items::ItemTextures, sets::ClientSet,
};

/// Draws every dropped item as a billboard: one unlit quad with the item's
/// texture, turned to face the camera every frame. See
/// `docs/dropped-items.md` for the heavier options.
pub struct DroppedItemRenderPlugin;

/// The quad shared by every dropped item.
#[derive(Resource)]
struct BillboardMesh(Handle<Mesh>);

/// One material per item type, so every item of a type shares its mesh and
/// material and they batch into a single draw.
#[derive(Default, Resource)]
struct BillboardMaterials(HashMap<ItemId, Handle<StandardMaterial>>);

impl DroppedItemRenderPlugin {
    /// The size of the server's collision box (`DroppedItem::SIZE` in core).
    const SIZE: f32 = 0.5;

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
        changed: Query<(Entity, &DroppedItem), Changed<DroppedItem>>,
        all: Query<(Entity, &DroppedItem)>,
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
        for (entity, item) in items {
            let material = Self::material(
                item.stack.item.id,
                &mut cache,
                &mut materials,
                &textures,
            );
            commands.entity(entity).insert((
                Mesh3d(mesh.0.clone()),
                MeshMaterial3d(material),
                NotShadowCaster,
            ));
        }
    }

    fn face_camera(
        camera: Single<&Transform, With<FlyCamera>>,
        mut items: Query<
            &mut Transform,
            (With<DroppedItem>, Without<FlyCamera>),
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
                (Self::assign_materials, Self::face_camera)
                    .in_set(ClientSet::Render),
            );
    }
}
