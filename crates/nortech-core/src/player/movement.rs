use glam::Vec3;

#[derive(Debug, Clone, PartialEq)]
pub struct BodyState {
    pub velocity: Vec3,
    pub grounded: bool,
    pub last_jump_direction: Vec3,
}
