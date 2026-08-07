use bevy_ecs::{entity::Entity, resource::Resource};

#[derive(Resource)]
pub struct SpatialGridCSR {
    pub cell_size: f32,
    pub cells_per_row: usize,
    pub cell_count: usize,

    pub offsets: Vec<u32>,          // len = cell_count + 1
    pub entities: Vec<Entity>,      // all entities, grouped by cell
    pub positions: Vec<(f32, f32)>, // parallel to `entities`
}

impl SpatialGridCSR {
    pub fn new(world_size: usize, cell_size: usize) -> Self {
        let cells_per_row = (world_size as f32 / cell_size as f32).ceil() as usize;
        let cell_count = cells_per_row * cells_per_row;

        Self {
            cell_size: cell_size as f32,
            cells_per_row,
            cell_count,
            offsets: vec![0; cell_count + 1],
            entities: Vec::new(),
            positions: Vec::new(),
        }
    }

    #[inline(always)]
    fn cell_coords(&self, x: f32, y: f32) -> (usize, usize) {
        let cx = ((x / self.cell_size) as usize).min(self.cells_per_row - 1);
        let cy = ((y / self.cell_size) as usize).min(self.cells_per_row - 1);
        (cx, cy)
    }

    #[inline(always)]
    fn cell_id(&self, cx: usize, cy: usize) -> usize {
        cy * self.cells_per_row + cx
    }

    #[inline]
    fn cell_slice(&self, id: usize) -> (&[Entity], &[(f32, f32)]) {
        let s = self.offsets[id] as usize;
        let e = self.offsets[id + 1] as usize;
        (&self.entities[s..e], &self.positions[s..e])
    }
}

impl SpatialGridCSR {
    /// Visits every entity within `radius` of world point (x, y).
    /// Calls `visit(entity, entity_x, entity_y)` for each hit.
    pub fn query_radius(
        &self,
        x: f32,
        y: f32,
        radius: f32,
        mut visit: impl FnMut(Entity, f32, f32),
    ) {
        let r2 = radius * radius;

        let (min_cx, min_cy) = self.cell_coords((x - radius).max(0.0), (y - radius).max(0.0));
        let (max_cx, max_cy) = self.cell_coords(x + radius, y + radius);

        for cy in min_cy..=max_cy {
            for cx in min_cx..=max_cx {
                let id = self.cell_id(cx, cy);
                let (ents, poss) = self.cell_slice(id);

                for (&e, &(ex, ey)) in ents.iter().zip(poss.iter()) {
                    let dx = ex - x;
                    let dy = ey - y;
                    if dx * dx + dy * dy <= r2 {
                        visit(e, ex, ey);
                    }
                }
            }
        }
    }

    /// Convenience: find neighbors of an existing entity, excluding itself.
    pub fn query_neighbors(
        &self,
        self_entity: Entity,
        x: f32,
        y: f32,
        radius: f32,
        mut visit: impl FnMut(Entity, f32, f32),
    ) {
        self.query_radius(x, y, radius, |e, ex, ey| {
            if e != self_entity {
                visit(e, ex, ey);
            }
        });
    }
}
