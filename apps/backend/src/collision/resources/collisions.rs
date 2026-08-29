// collision/resources/collisions.rs
use crate::collision::utilities::collision_pair::CollisionData;
use bevy_ecs::{entity::Entity, resource::Resource};

#[derive(Resource, Default)]
pub struct Collisions {
    entities: Vec<Entity>,
    sparse: Vec<u32>,
    neighbor_start: Vec<u32>,
    neighbor_data: Vec<(u32, CollisionData)>,
}

impl Collisions {
    pub fn rebuild<I>(&mut self, all_entities: &[Entity], pairs: I)
    where
        I: IntoIterator<Item = (Entity, Entity, CollisionData)>,
    {
        for &e in &self.entities {
            let idx = e.index_u32() as usize;
            if idx < self.sparse.len() {
                self.sparse[idx] = u32::MAX;
            }
        }

        let max_index = all_entities.iter().map(|e| e.index_u32()).max().unwrap_or(0) as usize;
        if self.sparse.len() <= max_index {
            self.sparse.resize(max_index + 1, u32::MAX);
        }

        self.entities.clear();
        self.entities.extend_from_slice(all_entities);

        for (i, &e) in self.entities.iter().enumerate() {
            self.sparse[e.index_u32() as usize] = i as u32;
        }

        let n = self.entities.len();

        let dense_pairs: Vec<(u32, u32, CollisionData)> = pairs
            .into_iter()
            .filter_map(|(a, b, data)| {
                let ia = *self.sparse.get(a.index_u32() as usize)?;
                let ib = *self.sparse.get(b.index_u32() as usize)?;
                (ia != u32::MAX && ib != u32::MAX).then_some((ia, ib, data))
            })
            .collect();

        let mut degree = vec![0u32; n + 1];
        for &(i, j, _) in &dense_pairs {
            degree[i as usize + 1] += 1;
            degree[j as usize + 1] += 1;
        }
        for k in 0..n {
            degree[k + 1] += degree[k];
        }

        let mut cursor = degree.clone();
        let mut neighbor_data = vec![(0u32, CollisionData::default()); degree[n] as usize];

        for (i, j, data) in dense_pairs {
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
        match self.sparse.get(entity.index_u32() as usize).copied() {
            Some(d) if d != u32::MAX => Some(d),
            _ => None,
        }
    }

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
}
