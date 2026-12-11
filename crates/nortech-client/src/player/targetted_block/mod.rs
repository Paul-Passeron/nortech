use bevy::prelude::*;
use nortech_core::raycast::RaycastHitInfo;

use crate::{
    player::{Player, break_block::BreakOverlay},
    world::WorldRes,
};

#[cfg(test)]
mod test;

pub struct TargetedBlockPlugin;

#[derive(Resource, Default)]
pub struct TargettedBlock(pub Option<RaycastHitInfo>);

#[derive(Resource, Default, Deref, DerefMut)]
pub struct PreviousTargettedBlock(TargettedBlock);

#[derive(Default, Reflect, GizmoConfigGroup)]
struct BlockGizmos;

impl TargetedBlockPlugin {
    const MAX_REACH: f32 = 5.0;

    pub fn raycast(
        player: Single<&Transform, With<Player>>,
        world: Res<WorldRes>,
    ) -> Option<RaycastHitInfo> {
        let ray = player.forward().as_vec3();
        let hit_info = world.raycast(player.translation, ray)?;
        let as_vec3 = hit_info.block.as_vec3();
        if player.translation.distance(as_vec3) > Self::MAX_REACH {
            return None;
        }
        Some(hit_info)
    }

    pub fn update_targeted_block(
        player: Single<&Transform, With<Player>>,
        world: Res<WorldRes>,
        mut target: ResMut<TargettedBlock>,
        mut previous_target: ResMut<PreviousTargettedBlock>,
        mut overlay: Single<
            (&mut Transform, &mut BreakOverlay),
            Without<Player>,
        >,
    ) {
        let raycast = Self::raycast(player, world);
        if previous_target.0.0 != raycast {
            overlay.1.reset()
        }
        previous_target.0.0 = target.0;
        target.0 = raycast;
        if let Some(raycast) = raycast {
            *overlay.0.as_mut() = Transform::from_translation(
                raycast.block.as_vec3() + Vec3::splat(0.5),
            );
        }
    }

    fn draw_targeted_block(
        target: Res<TargettedBlock>,
        mut gizmos: Gizmos<BlockGizmos>,
    ) {
        let Some(info) = target.0 else { return };
        let center = info.block.as_vec3() + Vec3::splat(0.5);
        gizmos.cube(Transform::from_translation(center), Color::BLACK);
    }

    fn configure_gizmos(mut config_store: ResMut<GizmoConfigStore>) {
        let (config, _) = config_store.config_mut::<BlockGizmos>();
        config.line.width = 8.0;
        config.depth_bias = -0.001;
        config.line.joints = GizmoLineJoint::Round(4);
    }
}

impl WorldRes {
    const MAX_RAYCAST_DISTANCE: f32 = 256.0;

    pub fn raycast(&self, pos: Vec3, dir: Vec3) -> Option<RaycastHitInfo> {
        self.world.raycast(pos, dir, Self::MAX_RAYCAST_DISTANCE)
    }
}

impl Plugin for TargetedBlockPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TargettedBlock>()
            .init_resource::<PreviousTargettedBlock>()
            .init_gizmo_group::<BlockGizmos>()
            .add_systems(Startup, Self::configure_gizmos)
            .add_systems(
                Update,
                (Self::update_targeted_block, Self::draw_targeted_block)
                    .chain()
                    .after(super::movement::update_position),
            );
    }
}
