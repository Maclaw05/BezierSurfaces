use std::ops::Range;

use glam::DVec2;

#[derive(Clone, Copy, Debug)]
struct Edge {
    /// First row the edge no longer crosses.
    y_end: i32,
    /// x of the intersection of the edge with the center of the current row.
    x: f64,
    dx_dy: f64,
}

impl Edge {
    /// Edge of the segment a–b, clipped to `rows`. Also returns the first row it crosses,
    /// i.e. its edge table bucket. `None` if the edge crosses no row center.
    fn between(a: DVec2, b: DVec2, rows: &Range<i32>) -> Option<(i32, Self)> {
        let (top, bottom) = if a.y <= b.y { (a, b) } else { (b, a) };
        let y_start = first_pixel_at_or_after(top.y).max(rows.start);
        let y_end = first_pixel_at_or_after(bottom.y).min(rows.end);
        if y_start >= y_end {
            return None;
        }
        let dx_dy = (bottom.x - top.x) / (bottom.y - top.y);
        // x at the center of the first row (y_start + 0.5), not at the top end of the edge.
        let x = top.x + (f64::from(y_start) + 0.5 - top.y) * dx_dy;
        Some((y_start, Self { y_end, x, dx_dy }))
    }
}

/// Index of the first pixel whose center (i + 0.5) is ≥ `coordinate`.
fn first_pixel_at_or_after(coordinate: f64) -> i32 {
    (coordinate - 0.5).ceil() as i32
}

#[derive(Default)]
pub struct PolygonFiller {
    edge_table: Vec<Vec<Edge>>,
    active_edges: Vec<Edge>,
}

impl PolygonFiller {
    pub fn fill(
        &mut self,
        vertices: &[DVec2],
        width: usize,
        height: usize,
        mut plot: impl FnMut(i32, i32),
    ) {
        let Some(rows) = rows_to_scan(vertices, height) else {
            return;
        };
        self.build_edge_table(vertices, &rows);

        self.active_edges.clear();
        for y in rows.clone() {
            self.update_active_edges(y, rows.start);
            self.plot_spans(y, width as i32, &mut plot);
            self.advance_active_edges();
        }
    }

    fn build_edge_table(&mut self, vertices: &[DVec2], rows: &Range<i32>) {
        if self.edge_table.len() < rows.len() {
            self.edge_table.resize_with(rows.len(), Vec::new);
        }
        for (i, &a) in vertices.iter().enumerate() {
            let b = vertices[(i + 1) % vertices.len()];
            if let Some((start_row, edge)) = Edge::between(a, b, rows) {
                self.edge_table[(start_row - rows.start) as usize].push(edge);
            }
        }
    }

    fn update_active_edges(&mut self, y: i32, first_row: i32) {
        self.active_edges.retain(|edge| edge.y_end > y);
        self.active_edges
            .append(&mut self.edge_table[(y - first_row) as usize]);
        self.active_edges.sort_by(|a, b| a.x.total_cmp(&b.x));
    }

    fn plot_spans(&self, y: i32, width: i32, plot: &mut impl FnMut(i32, i32)) {
        for [left, right] in self.active_edges.as_chunks::<2>().0 {
            let x_start = first_pixel_at_or_after(left.x).max(0);
            let x_end = first_pixel_at_or_after(right.x).min(width);
            for x in x_start..x_end {
                plot(x, y);
            }
        }
    }

    fn advance_active_edges(&mut self) {
        for edge in &mut self.active_edges {
            edge.x += edge.dx_dy;
        }
    }
}

fn rows_to_scan(vertices: &[DVec2], height: usize) -> Option<Range<i32>> {
    if vertices.len() < 3 {
        return None;
    }
    let (min_y, max_y) = vertices
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
            (lo.min(v.y), hi.max(v.y))
        });
    let rows =
        first_pixel_at_or_after(min_y).max(0)..first_pixel_at_or_after(max_y).min(height as i32);
    (!rows.is_empty()).then_some(rows)
}
