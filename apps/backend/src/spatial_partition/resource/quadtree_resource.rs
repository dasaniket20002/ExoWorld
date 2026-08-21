use crate::{
    global::utilities::aabb::AABB,
    spatial_partition::utilities::quadtree::{Quadtree, QuadtreeElementLocation},
};
use bevy_ecs::{entity::Entity, resource::Resource};

#[derive(Resource)]
pub struct QuadtreeResource {
    quadtree: Quadtree<Entity>,
}

impl QuadtreeResource {
    pub fn new(world_bounds: AABB) -> Self {
        Self {
            quadtree: Quadtree::new(world_bounds),
        }
    }

    pub fn insert(&mut self, entity: Entity, bounds: AABB) -> QuadtreeElementLocation<Entity> {
        self.quadtree.insert(entity, bounds)
    }

    pub fn remove(&mut self, location: QuadtreeElementLocation<Entity>) {
        self.quadtree.remove(location);
    }

    pub fn relocate(&mut self, location: &mut QuadtreeElementLocation<Entity>, bounds: AABB) {
        self.quadtree.relocate(location, bounds);
    }

    pub fn search(&self, bounds: AABB) -> impl Iterator<Item = Entity> {
        self.quadtree
            .search(bounds)
            .into_iter()
            .map(|node| node.read().unwrap().value().0)
    }
}
