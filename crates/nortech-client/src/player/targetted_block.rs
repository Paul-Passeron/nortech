use bevy::prelude::*;
use nortech_core::raycast::RaycastHitInfo;

use crate::{player::Player, world::WorldRes};

pub struct TargetedBlockPlugin;

#[derive(Resource, Default)]
pub struct TargetedBlock(pub Option<RaycastHitInfo>);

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
        mut target: ResMut<TargetedBlock>,
    ) {
        target.0 = Self::raycast(player, world);
    }

    fn draw_targeted_block(
        target: Res<TargetedBlock>,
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
        app.init_resource::<TargetedBlock>()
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

#[cfg(test)]
mod test {
    use nortech_core::{
        BlockId, BlockPos, Chunk, ChunkPos, World, face::BlockFace,
        registry::blocks::BlockRegistry,
    };

    use super::*;
    use crate::world::WorldRes;

    /// One loaded chunk at the origin with a single stone block at `(5, 5, 5)`.
    fn world_with_block() -> WorldRes {
        let registry = BlockRegistry::default();
        let stone = registry.registry().get_id("stone").unwrap();
        let target = BlockPos::new(5, 5, 5).local();
        let mut world = World::empty();
        world.add_chunk_unchecked(
            ChunkPos::new(0, 0, 0),
            Chunk::from_function(|p| {
                if p == target { stone } else { BlockId::AIR }
            }),
        );
        WorldRes { world, chunks_to_mesh: Vec::new() }
    }

    #[test]
    fn hits_block_straight_ahead() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::X);
        assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
    }

    #[test]
    fn hits_block_diagonally() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(1.5, 1.5, 1.5), Vec3::ONE);
        assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
    }

    #[test]
    fn hits_block_going_negative() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y);
        assert_eq!(hit.map(|x| x.block), Some(BlockPos::new(5, 5, 5)));
    }

    #[test]
    fn misses_when_aiming_away() {
        let w = world_with_block();
        assert_eq!(w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::NEG_X), None);
    }

    #[test]
    fn grazing_past_a_block_misses_it() {
        let w = world_with_block();
        // Passes just above the block's top face.
        let hit = w.raycast(Vec3::new(0.5, 6.01, 5.5), Vec3::X);
        assert_eq!(hit, None);
    }

    #[test]
    fn reports_the_face_the_ray_entered_through() {
        let w = world_with_block();
        let cases = [
            (Vec3::new(0.5, 5.5, 5.5), Vec3::X, BlockFace::West),
            (Vec3::new(9.5, 5.5, 5.5), Vec3::NEG_X, BlockFace::East),
            (Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y, BlockFace::Top),
            (Vec3::new(5.5, 0.5, 5.5), Vec3::Y, BlockFace::Bottom),
            (Vec3::new(5.5, 5.5, 0.5), Vec3::Z, BlockFace::North),
            (Vec3::new(5.5, 5.5, 9.5), Vec3::NEG_Z, BlockFace::South),
        ];
        for (pos, dir, face) in cases {
            let hit = w.raycast(pos, dir);
            assert_eq!(
                hit,
                Some(RaycastHitInfo { block: BlockPos::new(5, 5, 5), face }),
                "{dir}"
            );
        }
    }

    #[test]
    fn placing_on_the_hit_face_lands_where_the_ray_came_from() {
        let w = world_with_block();
        let info = w.raycast(Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y).unwrap();
        assert_eq!(info.block + info.face, BlockPos::new(5, 6, 5));
    }

    #[test]
    fn zero_direction_returns_none() {
        let w = world_with_block();
        assert_eq!(w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::ZERO), None);
    }
}
