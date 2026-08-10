use bevy_ecs::{entity::Entity, resource::Resource};

#[derive(Copy, Clone)]
pub struct SpatialGridParams {
    pub cell_size: f32,
    pub cells_per_row: usize,
    pub cell_count: usize,
}

#[derive(Resource)]
pub struct SpatialGridCSR {
    pub params: SpatialGridParams,

    // stores the offsets from which each cells starts; [0, 4, 4, 9] -> means cell 0 starts at 0, cell 1 starts at 4, cell 2 starts at 4 (means cell 1 has 0 elements), cell 3 starts at 9
    pub offsets: Vec<usize>, // len = cell_count + 1
    // list of entities stored in continious memory
    pub entities: Vec<Entity>, // all entities, grouped by cell
    // list of positions of each entities
    pub positions: Vec<(f32, f32)>,
}

impl SpatialGridCSR {
    pub fn new(world_size: usize, cell_size: usize, max_entities: usize) -> Self {
        let cells_per_row = (world_size as f32 / cell_size as f32).ceil() as usize;
        let cell_count = cells_per_row * cells_per_row;

        Self {
            params: SpatialGridParams {
                cell_size: cell_size as f32,
                cells_per_row,
                cell_count,
            },

            offsets: Vec::with_capacity(cell_count + 1),
            entities: Vec::with_capacity(max_entities),
            positions: Vec::with_capacity(max_entities),
        }
    }

    #[inline(always)]
    pub fn g_cell_coords(x: f32, y: f32, params: SpatialGridParams) -> (usize, usize) {
        let cx = ((x / params.cell_size) as usize).min(params.cells_per_row - 1);
        let cy = ((y / params.cell_size) as usize).min(params.cells_per_row - 1);
        (cx, cy)
    }

    #[inline(always)]
    pub fn cell_coords(&self, x: f32, y: f32) -> (usize, usize) {
        SpatialGridCSR::g_cell_coords(x, y, self.params)
    }

    #[inline(always)]
    pub fn g_cell_id(cx: usize, cy: usize, params: SpatialGridParams) -> usize {
        cy * params.cells_per_row + cx
    }

    #[inline(always)]
    pub fn cell_id(&self, cx: usize, cy: usize) -> usize {
        SpatialGridCSR::g_cell_id(cx, cy, self.params)
    }

    #[inline]
    pub fn get_entities_from_cell_id(&self, id: usize) -> (&[Entity], &[(f32, f32)]) {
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
                let (ents, poss) = self.get_entities_from_cell_id(id);

                for (&e, &pos) in ents.iter().zip(poss.iter()) {
                    let dx = pos.0 - x;
                    let dy = pos.1 - y;
                    if dx * dx + dy * dy <= r2 {
                        visit(e, pos.0, pos.1);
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
