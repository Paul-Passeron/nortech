use bevy::prelude::*;

use crate::dropped_items::DroppedItem;

/// Draws every dropped item as the same plain sphere. Placeholder until items
/// get their textures (see `docs/dropped-items.md`).
pub struct DroppedItemRenderPlugin;

/// Mesh and material shared by every dropped item, so they batch together.
#[derive(Resource)]
struct DroppedItemAssets {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl DroppedItemRenderPlugin {
    /// Half of the server's collision box (`DroppedItem::SIZE` in core).
    const RADIUS: f32 = 0.25;

    fn create_assets(
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<StandardMaterial>>,
    ) {
        commands.insert_resource(DroppedItemAssets {
            mesh: meshes.add(Sphere::new(Self::RADIUS)),
            material: materials.add(Color::srgb(0.9, 0.75, 0.1)),
        });
    }

    fn add_sphere(
        add: On<Add<DroppedItem>>,
        mut commands: Commands,
        assets: Res<DroppedItemAssets>,
    ) {
        commands.entity(add.entity).insert((
            Mesh3d(assets.mesh.clone()),
            MeshMaterial3d(assets.material.clone()),
        ));
    }
}

impl Plugin for DroppedItemRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::create_assets)
            .add_observer(Self::add_sphere);
    }
}
