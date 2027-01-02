//! Centered, bounded and equal-track rectangles.
use crate::{Rect, render::MAX_SURFACE_CELLS};

/// Center a modal, clipping it to its parent.
pub fn center(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    Rect::new(
        area.x.saturating_add((area.width - w) / 2),
        area.y.saturating_add((area.height - h) / 2),
        w,
        h,
    )
}

/// Bound a reported terminal size to one default surface. Ordinary sizes are
/// unchanged. Larger ones show a 360 × 120 viewport at the top left.
pub fn fit((width, height): (usize, usize)) -> (usize, usize) {
    if width.saturating_mul(height) > MAX_SURFACE_CELLS {
        (width.min(360), height.min(120))
    } else {
        (width, height)
    }
}

/// Row-major, equal-weight cells with shared gaps. Remainders go to the last tracks.
/// Empty tracks are omitted. Invalid or oversized track counts return an empty grid.
pub fn grid(area: Rect, cols: u16, rows: u16, gap: u16) -> Vec<Rect> {
    if cols == 0 || rows == 0 || u32::from(cols) * u32::from(rows) > 65536 {
        return vec![];
    }
    let axis = |origin: u16, total: u16, n: u16, i: u16| {
        let gap = gap.min(total / n);
        let free = total - gap * (n - 1);
        let at = |k: u16| (u32::from(free) * u32::from(k) / u32::from(n)) as u16;
        (origin.saturating_add(at(i) + gap * i), at(i + 1) - at(i))
    };
    let mut result = Vec::new();
    for row in 0..rows {
        let (y, h) = axis(area.y, area.height, rows, row);
        for col in 0..cols {
            let (x, w) = axis(area.x, area.width, cols, col);
            if w > 0 && h > 0 {
                result.push(Rect::new(x, y, w, h));
            }
        }
    }
    result
}
