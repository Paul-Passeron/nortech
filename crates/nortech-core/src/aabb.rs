use glam::Vec3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const fn new(min: Vec3, max: Vec3) -> Self {
        Self { min, max }
    }

    pub fn intersects(&self, other: &Self) -> bool {
        if !self.min.cmple(other.max).all() {
            return false;
        }

        if !self.max.cmpge(other.min).all() {
            return false;
        }

        true
    }

    pub fn center(self) -> Vec3 {
        self.min.midpoint(self.max)
    }
}

impl std::ops::Add<Vec3> for Aabb {
    type Output = Self;

    fn add(self, rhs: Vec3) -> Self {
        Self { min: self.min + rhs, max: self.max + rhs }
    }
}
