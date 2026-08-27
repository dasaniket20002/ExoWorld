use bevy_math::Vec2;

pub struct UniformGrid {
    inv_cell_size: f32,
    origin: Vec2,
    cols: i32,
    rows: i32,
    cell_start: Vec<u32>,
    dense_indices: Vec<u32>,
}

impl UniformGrid {
    pub fn build(positions: &[Vec2], cell_size: f32, world_half_size: f32) -> Self {
        let origin = Vec2::splat(-world_half_size);
        let inv_cell_size = 1.0 / cell_size;
        let dim = ((world_half_size * 2.0) * inv_cell_size).ceil() as i32 + 2;
        let cols = dim;
        let rows = dim;

        let cell_of = |p: Vec2| -> usize {
            let local = p - origin;
            let cx = ((local.x * inv_cell_size) as i32).clamp(0, cols - 1);
            let cy = ((local.y * inv_cell_size) as i32).clamp(0, rows - 1);
            (cy * cols + cx) as usize
        };

        let cell_of_point: Vec<usize> = positions.iter().map(|&p| cell_of(p)).collect();

        let cell_count = (cols * rows) as usize;
        let mut cell_start = vec![0u32; cell_count + 1];

        // Counting sort: histogram.
        for &c in &cell_of_point {
            cell_start[c + 1] += 1;
        }

        // Prefix sum -> offsets.
        for i in 0..cell_count {
            cell_start[i + 1] += cell_start[i];
        }

        // Scatter.
        let mut cursor = cell_start.clone();
        let mut dense_indices = vec![0u32; positions.len()];

        for (i, &c) in cell_of_point.iter().enumerate() {
            let pos = cursor[c] as usize;
            dense_indices[pos] = i as u32;
            cursor[c] += 1;
        }

        Self {
            inv_cell_size,
            origin,
            cols,
            rows,
            cell_start,
            dense_indices,
        }
    }

    #[inline]
    fn cell_coords(&self, p: Vec2) -> (i32, i32) {
        let local = p - self.origin;
        (
            (local.x * self.inv_cell_size) as i32,
            (local.y * self.inv_cell_size) as i32,
        )
    }

    #[inline]
    fn cell_slice(&self, cx: i32, cy: i32) -> &[u32] {
        if cx < 0 || cy < 0 || cx >= self.cols || cy >= self.rows {
            return &[];
        }

        let idx = (cy * self.cols + cx) as usize;
        let start = self.cell_start[idx] as usize;
        let end = self.cell_start[idx + 1] as usize;

        &self.dense_indices[start..end]
    }

    /// Visits every dense index in the 3x3 neighborhood of `p`.
    #[inline]
    pub fn for_each_neighbor(&self, p: Vec2, mut f: impl FnMut(u32)) {
        let (cx, cy) = self.cell_coords(p);

        for ny in cy - 1..=cy + 1 {
            for nx in cx - 1..=cx + 1 {
                for &idx in self.cell_slice(nx, ny) {
                    f(idx);
                }
            }
        }
    }
}
