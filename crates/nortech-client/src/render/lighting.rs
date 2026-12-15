use bevy::{camera::visibility::RenderLayers, prelude::*};

use crate::render::hand::HAND_RENDER_LAYER;

pub struct LightingPlugin;

impl Plugin for LightingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.75, 0.85, 1.0),
            brightness: 500.0,
            ..default()
        })
        .add_systems(Startup, spawn_sun);
    }
}

fn spawn_sun(mut commands: Commands) {
    commands.spawn((
        DirectionalLight { shadow_maps_enabled: true, ..default() },
        Transform::from_xyz(0.1, 0.3, 0.58).looking_at(Vec3::ZERO, Vec3::Y),
        RenderLayers::from_layers(&[0, HAND_RENDER_LAYER]),
    ));
}
