use bevy_ecs::{entity::Entity, resource::Resource};
use double_linked_list::DoubleLinkedListNodeRef;
use quadtree::{AABB, Element, Quadtree, QuadtreeElementLocation};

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

    pub fn insert(&self, entity: Entity, bounds: AABB) -> QuadtreeElementLocation<Entity> {
        self.quadtree.insert(entity, bounds)
    }

    pub fn remove(
        &self,
        location: QuadtreeElementLocation<Entity>,
    ) -> DoubleLinkedListNodeRef<Element<Entity>> {
        self.quadtree.remove(location)
    }

    pub fn relocate(&self, location: &mut QuadtreeElementLocation<Entity>, bounds: AABB) {
        self.quadtree.relocate(location, bounds);
    }

    pub fn search(&self, bounds: AABB) -> impl Iterator<Item = Entity> {
        self.quadtree
            .search(bounds)
            .into_iter()
            .map(|node| node.read().value().0)
    }
}
