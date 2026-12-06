use std::collections::VecDeque;

use bevy::ecs::resource::Resource;
use glam::Vec3;
use nortech_core::{player::PlayerPosition, protocol::PlayerMoveId};

#[derive(Debug, Clone, Copy)]
pub struct PendingMovement {
    /// Id of this movement
    id: PlayerMoveId,

    /// Delta to previous position
    delta_position: Vec3,

    /// Absolute yaw, will be overriden by next edit
    yaw: f32,
    /// Absolute pitch, will be overriden by next edit
    pitch: f32,
}

/// Edits applied by the client that the server hasn't answered yet, oldest
/// first.
#[derive(Debug, Default, Resource)]
pub struct PendingMovements {
    next_id: PlayerMoveId,
    pending: VecDeque<PendingMovement>,
}

impl PendingMovements {
    pub fn predict(
        &mut self,
        delta_position: Vec3,
        yaw: f32,
        pitch: f32,
    ) -> PlayerMoveId {
        let id = self.next_id;
        self.next_id = self.next_id.next();
        self.pending.push_back(PendingMovement {
            id,
            delta_position,
            yaw,
            pitch,
        });
        id
    }

    pub fn flush_out_of_date(&mut self, latest_answer: PlayerMoveId) {
        loop {
            if self
                .pending
                .pop_front_if(|mvt| latest_answer.is_newer_or_same(mvt.id))
                .is_none()
            {
                break;
            }
        }
    }

    pub fn reapply(&self, mut position: PlayerPosition) -> PlayerPosition {
        for mvt in self.pending.iter() {
            position.position += mvt.delta_position;
        }

        // Only do that at the end as these are absolutes
        if let Some(last) = self.pending.back() {
            position.yaw = last.yaw;
            position.pitch = last.pitch;
        }

        position
    }

    pub fn earliest(&self) -> Option<PlayerMoveId> {
        self.pending.front().map(|mvt| mvt.id)
    }
}
