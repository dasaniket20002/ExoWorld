// collision/resources/collisions.rs
use bevy_ecs::{entity::Entity, resource::Resource};

use crate::collisions::utilities::CollisionData;

#[derive(Resource, Default)]
pub struct Collisions {
    entities: Vec<Entity>,                    // dense index -> Entity (this frame)
    sparse: Vec<u32>,                         // entity.index() -> dense index (u32::MAX = absent)
    neighbor_start: Vec<u32>,                 // CSR offsets, len = n + 1
    neighbor_data: Vec<(u32, CollisionData)>, // dense neighbor idx + data
}

impl Collisions {
    /// `entities` is this frame's dense index -> Entity table.
    /// `pairs` are (dense_i, dense_j, data) with normal oriented i -> j.
    pub fn rebuild(&mut self, entities: Vec<Entity>, pairs: Vec<(u32, u32, CollisionData)>) {
        let n = entities.len();

        // Reset only the slots we touched last frame (avoids O(max_index) clears).
        for &e in &self.entities {
            let idx = e.index_u32() as usize;
            if idx < self.sparse.len() {
                self.sparse[idx] = u32::MAX;
            }
        }

        let max_index = entities.iter().map(|e| e.index_u32()).max().unwrap_or(0) as usize;
        if self.sparse.len() <= max_index {
            self.sparse.resize(max_index + 1, u32::MAX);
        }

        for (i, &e) in entities.iter().enumerate() {
            self.sparse[e.index_u32() as usize] = i as u32;
        }

        self.entities = entities;

        // Counting sort by dense index (2 entries per pair, one per direction).
        let mut degree = vec![0u32; n + 1];
        for &(i, j, _) in &pairs {
            degree[i as usize + 1] += 1;
            degree[j as usize + 1] += 1;
        }

        for k in 0..n {
            degree[k + 1] += degree[k];
        }

        let mut cursor = degree.clone();
        let mut neighbor_data = vec![(0u32, CollisionData::default()); degree[n] as usize];

        for (i, j, data) in pairs {
            let ci = cursor[i as usize] as usize;
            neighbor_data[ci] = (j, data);
            cursor[i as usize] += 1;

            let cj = cursor[j as usize] as usize;
            neighbor_data[cj] = (i, data.flipped());
            cursor[j as usize] += 1;
        }

        self.neighbor_start = degree;
        self.neighbor_data = neighbor_data;
    }

    #[inline]
    fn dense_of(&self, entity: Entity) -> Option<u32> {
        let idx = entity.index_u32() as usize;
        match self.sparse.get(idx).copied() {
            Some(d) if d != u32::MAX => Some(d),
            _ => None,
        }
    }

    /// O(1) to find the entity, then a short linear scan over its (small) degree.
    #[inline]
    pub fn get(&self, a: Entity, b: Entity) -> Option<&CollisionData> {
        let da = self.dense_of(a)?;
        let db = self.dense_of(b)?;

        let start = self.neighbor_start[da as usize] as usize;
        let end = self.neighbor_start[da as usize + 1] as usize;

        self.neighbor_data[start..end]
            .iter()
            .find(|(idx, _)| *idx == db)
            .map(|(_, data)| data)
    }

    #[inline]
    pub fn contains(&self, a: Entity, b: Entity) -> bool {
        self.get(a, b).is_some()
    }

    #[inline]
    pub fn neighbors(&self, entity: Entity) -> impl Iterator<Item = (Entity, &CollisionData)> {
        let range = self
            .dense_of(entity)
            .map(|d| {
                let start = self.neighbor_start[d as usize] as usize;
                let end = self.neighbor_start[d as usize + 1] as usize;
                start..end
            })
            .unwrap_or(0..0);

        self.neighbor_data[range]
            .iter()
            .map(|(idx, data)| (self.entities[*idx as usize], data))
    }

    #[inline]
    pub fn collision_count(&self, entity: Entity) -> usize {
        self.dense_of(entity)
            .map(|d| {
                (self.neighbor_start[d as usize + 1] - self.neighbor_start[d as usize]) as usize
            })
            .unwrap_or(0)
    }

    #[inline]
    pub fn is_colliding(&self, entity: Entity) -> bool {
        self.collision_count(entity) > 0
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.neighbor_data.len() / 2
    }
}
