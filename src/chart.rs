//! Bounded, equally spaced time series. Missing values interrupt the trace.
use crate::{Canvas, Rect, Role};
use std::collections::VecDeque;

/// Rolling sample window. The host chooses units and cadence.
pub struct History {
    samples: VecDeque<Option<u64>>,
    limit: usize,
}
impl History {
    /// Retain at most this many samples. Zero disables collection.
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            samples: VecDeque::new(),
        }
    }
    /// Record a value, or None for an unavailable interval.
    pub fn push(&mut self, value: Option<u64>) {
        if self.limit == 0 {
            return;
        }
        if self.samples.len() == self.limit {
            self.samples.pop_front();
        }
        self.samples.push_back(value);
    }
    /// Last sample, if present.
    pub fn latest(&self) -> Option<u64> {
        self.samples.back().copied().flatten()
    }
    /// Min and max of each bucket. Preserve isolated peaks, never average across gaps.
    pub fn envelope(&self, width: usize) -> Vec<Option<(u64, u64)>> {
        let n = self.samples.len();
        let cols = width.min(n);
        let edge = |i: usize| (i as u128 * n as u128 / cols as u128) as usize;
        (0..cols)
            .map(|x| {
                let mut lo = u64::MAX;
                let mut hi = 0;
                for v in self.samples.range(edge(x)..edge(x + 1)) {
                    let v = (*v)?;
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
                Some((lo, hi))
            })
            .collect()
    }
}
/// Graph drawing mode.
#[derive(Clone, Copy)]
pub enum Plot {
    /// Connect samples using two by four subcells per character.
    Line,
    /// Fill down to zero.
    Area,
    /// Independent columns from zero.
    Bars,
}
/// One trace. Later traces own the color of shared cells.
pub struct Series<'a> {
    /// Samples in chronological order.
    pub values: &'a History,
    /// Stroke or fill style.
    pub role: Role,
    /// How to join adjacent samples.
    pub plot: Plot,
}
impl Canvas {
    /// Plot a shared time window, right-aligned. Provide a fixed ceiling or use
    /// the maximum observed value. Returns the scale for axis labels.
    pub fn plot(&mut self, area: Rect, series: &[Series<'_>], ceiling: Option<u64>) -> u64 {
        let area = self.area().intersection(area);
        let ascii = self.design.ascii;
        let (dx, dy) = if ascii { (1, 1) } else { (2, 4) };
        let width = usize::from(area.width) * dx;
        let height = usize::from(area.height) * dy;
        let max = ceiling
            .unwrap_or_else(|| {
                series
                    .iter()
                    .flat_map(|s| s.values.samples.iter().flatten())
                    .copied()
                    .max()
                    .unwrap_or(1)
            })
            .max(1);
        if area.is_empty() {
            return max;
        }
        let mut cells = vec![(0u8, Role::Grid); area.area() as usize];
        let scale = |v: u64| {
            height - 1 - (u128::from(v.min(max)) * (height - 1) as u128 / u128::from(max)) as usize
        };
        for s in series {
            let points = s.values.envelope(width);
            let mut last = None;
            for (i, p) in points.iter().enumerate() {
                let Some((lo, hi)) = p else {
                    last = None;
                    continue;
                };
                let x = width - points.len() + i;
                let y = scale(*hi);
                let prev = last.unwrap_or(y);
                let (first, end) = match s.plot {
                    Plot::Area | Plot::Bars => (y, height - 1),
                    Plot::Line => (y.min(prev), scale(*lo).max(prev)),
                };
                for row in first..=end {
                    let cell = &mut cells[row / dy * usize::from(area.width) + x / dx];
                    cell.0 |= [[1, 2, 4, 64], [8, 16, 32, 128]][x % dx][row % dy];
                    cell.1 = s.role;
                }
                last = Some(y);
            }
        }
        for (i, (bits, role)) in cells.into_iter().enumerate() {
            let w = usize::from(area.width);
            let ch = if bits == 0 {
                ' '
            } else if ascii {
                '#'
            } else {
                char::from_u32(0x2800 + u32::from(bits)).unwrap_or(' ')
            };
            let mut buf = [0; 4];
            self.buffer.set_string(
                area.x + (i % w) as u16,
                area.y + (i / w) as u16,
                ch.encode_utf8(&mut buf),
                self.style(role),
            );
        }
        max
    }

    /// Stacked gauge with stable cumulative rounding. Missing capacity is left unfilled.
    pub fn gauge(&mut self, area: Rect, parts: &[(u64, Role)], total: u64) {
        let a = self.area().intersection(area);
        if a.is_empty() {
            return;
        }
        let mut from = 0;
        let mut used = 0u64;
        let glyph = if self.design.ascii { "#" } else { "█" };
        self.label(
            a,
            &(if self.design.ascii { "-" } else { "░" }).repeat(a.width.into()),
            Role::Grid,
        );
        for &(v, role) in parts {
            used = used.saturating_add(v).min(total);
            let to = (u128::from(used) * u128::from(a.width) / u128::from(total.max(1))) as usize;
            self.text(
                usize::from(a.x) + from,
                a.y.into(),
                to - from,
                &glyph.repeat(to - from),
                role,
            );
            from = to;
        }
    }
}
