use crate::collision::utilities::collision_pair::{CollisionData, CollisionKey};
use bevy_ecs::{entity::Entity, resource::Resource};
use std::collections::HashMap;

/// Neighbors are stored with the normal already oriented
/// away from the entity the list belongs to.
type Neighbors = Vec<(Entity, CollisionData)>;

#[derive(Resource, Default)]
pub struct Collisions {
    pairs: HashMap<CollisionKey, CollisionData>,
    adjacency: HashMap<Entity, Neighbors>,
}

impl Collisions {
    /// Rebuilds both the pair map and the adjacency lists from a fresh
    /// batch of detected collisions (e.g. the merged result of a
    /// parallel broad/narrow phase pass).
    pub fn replace<I>(&mut self, collisions: I)
    where
        I: IntoIterator<Item = (CollisionKey, CollisionData)>,
    {
        self.pairs.clear();
        self.adjacency.clear();

        for (key, data) in collisions {
            self.adjacency
                .entry(key.a())
                .or_default()
                .push((key.b(), data));

            self.adjacency
                .entry(key.b())
                .or_default()
                .push((key.a(), data.flipped()));

            self.pairs.insert(key, data);
        }
    }

    #[inline]
    pub fn clear(&mut self) {
        self.pairs.clear();
        self.adjacency.clear();
    }

    /// O(1) expected: are `a` and `b` colliding?
    #[inline]
    pub fn get(&self, a: Entity, b: Entity) -> Option<&CollisionData> {
        if a == b {
            return None;
        }

        self.pairs.get(&CollisionKey::new(a, b))
    }

    #[inline]
    pub fn contains(&self, a: Entity, b: Entity) -> bool {
        if a == b {
            return false;
        }

        self.pairs.contains_key(&CollisionKey::new(a, b))
    }

    /// O(1) + O(degree): everything `entity` is currently colliding with.
    ///
    /// Normals point away from `entity` towards the other body.
    #[inline]
    pub fn neighbors(&self, entity: Entity) -> impl Iterator<Item = (Entity, &CollisionData)> {
        self.adjacency
            .get(&entity)
            .into_iter()
            .flat_map(|list| list.iter().map(|(other, data)| (*other, data)))
    }

    #[inline]
    pub fn is_colliding(&self, entity: Entity) -> bool {
        self.adjacency
            .get(&entity)
            .is_some_and(|list| !list.is_empty())
    }

    #[inline]
    pub fn collision_count(&self, entity: Entity) -> usize {
        self.adjacency.get(&entity).map_or(0, |list| list.len())
    }

    #[inline]
    pub fn iter(&self) -> impl Iterator<Item = (&CollisionKey, &CollisionData)> {
        self.pairs.iter()
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.pairs.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }
}
