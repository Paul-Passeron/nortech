use bevy::prelude::*;
use movement::{CameraSensitivity, FlyCamera};
use nortech_core::{BlockId, BlockPos, player::PLAYER_EYE_HEIGHT};

use crate::{
    Welcomed,
    player::movement::{update_look, update_position},
    sets::ClientSet,
    world::WorldRes,
};

pub mod movement;

pub struct PlayerPlugin;

#[derive(Debug, Component)]
#[require(CameraSensitivity, Transform)]
pub struct Player;

impl PlayerPlugin {
    const SPAWN_EYE_POSITION: Vec3 =
        Vec3::new(7.0, 7.0 + PLAYER_EYE_HEIGHT, 7.0);
    const SPAWN_EYE_DIRECTION: Vec3 = Vec3::new(1.0, 0.0, 0.0);
    const MAX_REACH: f32 = 5.0;

    fn spawn_player(mut commands: Commands) {
        commands.spawn((
            Player,
            Visibility::default(),
            Transform::from_translation(Self::SPAWN_EYE_POSITION).looking_at(
                Self::SPAWN_EYE_POSITION + Self::SPAWN_EYE_DIRECTION,
                Vec3::Y,
            ),
            children![FlyCamera],
        ));
    }

    fn get_welcomed(
        welcome: On<Welcomed>,
        mut player: Single<&mut Transform, With<Player>>,
    ) {
        player.translation = welcome.spawn;
    }

    pub fn raycast(
        player: Single<&Transform, With<Player>>,
        world: Res<WorldRes>,
    ) -> Option<BlockPos> {
        let ray = player.forward().as_vec3();
        let found = world.raycast(player.translation, ray)?;
        let as_vec3 = found.as_vec3();
        if player.translation.distance(as_vec3) > Self::MAX_REACH {
            return None;
        }
        Some(found)
    }

    
}

impl WorldRes {
    const MAX_RAYCAST_DISTANCE: f32 = 256.0;

    pub fn raycast(&self, pos: Vec3, dir: Vec3) -> Option<BlockPos> {
        let dir = dir.try_normalize()?;

        let mut block = pos.floor().as_ivec3();
        let step = dir.signum().as_ivec3();
        let t_delta = dir.recip().abs();
        let next_boundary = block.as_vec3() + dir.signum().max(Vec3::ZERO);
        let mut t_max = (next_boundary - pos) / dir;
        for axis in 0..3 {
            if dir[axis] == 0.0 {
                t_max[axis] = f32::INFINITY;
            }
        }

        loop {
            let block_pos = BlockPos::new(block.x, block.y, block.z);
            if self.world.get_block(block_pos)? != BlockId::AIR {
                return Some(block_pos);
            }

            let axis = t_max.min_position();
            if t_max[axis] > Self::MAX_RAYCAST_DISTANCE {
                return None;
            }
            t_max[axis] += t_delta[axis];
            block[axis] += step[axis];
        }
    }
}

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, Self::spawn_player)
            .add_systems(
                Update,
                (update_look, update_position).in_set(ClientSet::Input),
            )
            .add_observer(Self::get_welcomed);
    }
}

#[cfg(test)]
mod test {
    use nortech_core::{Chunk, ChunkPos, World};

    use super::*;

    /// One loaded chunk at the origin with a single stone block at `(5, 5, 5)`.
    fn world_with_block() -> WorldRes {
        let target = BlockPos::new(5, 5, 5).local();
        let mut world = World::empty();
        world.add_chunk_unchecked(
            ChunkPos::new(0, 0, 0),
            Chunk::from_function(|p| {
                if p == target { BlockId::STONE } else { BlockId::AIR }
            }),
        );
        WorldRes { world, chunks_to_mesh: Vec::new() }
    }

    #[test]
    fn hits_block_straight_ahead() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::X);
        assert_eq!(hit, Some(BlockPos::new(5, 5, 5)));
    }

    #[test]
    fn hits_block_diagonally() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(1.5, 1.5, 1.5), Vec3::ONE);
        assert_eq!(hit, Some(BlockPos::new(5, 5, 5)));
    }

    #[test]
    fn hits_block_going_negative() {
        let w = world_with_block();
        let hit = w.raycast(Vec3::new(5.5, 12.3, 5.5), Vec3::NEG_Y);
        assert_eq!(hit, Some(BlockPos::new(5, 5, 5)));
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
    fn zero_direction_returns_none() {
        let w = world_with_block();
        assert_eq!(w.raycast(Vec3::new(0.5, 5.5, 5.5), Vec3::ZERO), None);
    }
}
