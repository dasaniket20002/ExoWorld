pub struct AABB {
    pub min: (f32, f32),
    pub max: (f32, f32),
}

impl AABB {
    pub fn from_center_and_size(center: (f32, f32), radius: f32) -> Self {
        let half_size = radius * 0.5;
        Self {
            min: (center.0 - half_size, center.1 - half_size),
            max: (center.0 + half_size, center.1 + half_size),
        }
    }

    pub fn contains(&self, other: &AABB) -> bool {
        other.min.0 >= self.min.0
            && other.min.1 >= self.min.1
            && other.max.0 <= self.max.0
            && other.max.1 <= self.max.1
    }

    pub fn overlaps(&self, other: &AABB) -> bool {
        self.min.0 <= other.max.0
            && self.max.0 >= other.min.0
            && self.min.1 <= other.max.1
            && self.max.1 >= other.min.1
    }
}
