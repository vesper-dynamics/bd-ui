//! Resizable splits and host-owned scroll positions.
use crate::{Direction, Rect};

/// Relative split position in percent. Host handles drag/capture events.
#[derive(Clone, Copy, Debug)]
pub struct Split {
    /// Left/right or top/bottom.
    pub direction: Direction,
    /// Requested first portion.
    pub percent: u16,
    /// Minimum cells per side, relaxed on very small displays.
    pub minimum: u16,
}

impl Split {
    /// Adjust from a zero-based cell offset within the parent.
    pub fn drag(&mut self, offset: u16, length: u16) {
        if length > 1 {
            self.percent = ((u32::from(offset) * 100) / u32::from(length - 1)).min(100) as u16;
        }
    }

    /// First pane, one-cell handle, second pane. No overlap.
    pub fn areas(&self, area: Rect) -> [Rect; 3] {
        let horizontal = self.direction == Direction::Horizontal;
        let total = if horizontal { area.width } else { area.height };
        let free = total.saturating_sub(1);
        let min = self.minimum.min(free / 2);
        let n = ((u32::from(free) * u32::from(self.percent.min(100)) / 100) as u16)
            .clamp(min, free - min);
        let mut offset = 0;
        [n, total.min(1), free - n].map(|size| {
            let mut part = area;
            if horizontal {
                part.x = area.x.saturating_add(offset);
                part.width = size;
            } else {
                part.y = area.y.saturating_add(offset);
                part.height = size;
            }
            offset += size;
            part
        })
    }
}

/// Host-owned scroll position for a lazy data source.
#[derive(Default, Debug, Clone, Copy)]
pub struct Viewport {
    /// Index of the first visible item.
    pub offset: usize,
}

impl Viewport {
    /// Scroll and clamp against a changing dataset.
    pub fn scroll(&mut self, delta: isize, len: usize, height: usize) {
        self.offset = self
            .offset
            .saturating_add_signed(delta)
            .min(len.saturating_sub(height));
    }
    /// The only item indices needed to render the current frame.
    pub fn range(&self, len: usize, height: usize) -> std::ops::Range<usize> {
        let start = self.offset.min(len.saturating_sub(height));
        start..start.saturating_add(height).min(len)
    }
}
