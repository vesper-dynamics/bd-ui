//! Reusable panel geometry, resizable splits and viewport math.
use crate::{Border, Borders, Canvas, Direction, Rect, Role, plain};
use ratatui_core::{
    symbols::border,
    widgets::{StatefulWidget, Widget},
};
use ratatui_widgets::{
    block::{Block, Padding},
    borders::BorderType,
};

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

/// Outlined region. Omit one shared side on adjoining regions.
pub struct Frame<'a> {
    /// Top heading.
    pub title: &'a str,
    /// Bottom shortcut hint or status.
    pub footer: &'a str,
    /// Explicit stroke override.
    pub border: Option<Border>,
    /// Visible edges.
    pub edges: Borders,
    /// Horizontal and vertical insets.
    pub padding: Option<(u16, u16)>,
    /// Use the active outline.
    pub active: bool,
    /// Optional custom single-cell glyphs.
    pub glyphs: Option<border::Set<'a>>,
}

impl<'a> Frame<'a> {
    /// A titled frame using the current appearance.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            footer: "",
            border: None,
            edges: Borders::ALL,
            padding: None,
            active: false,
            glyphs: None,
        }
    }
}

impl Canvas {
    /// Draw the perimeter and return its usable inner rectangle.
    pub fn frame(&mut self, area: Rect, f: Frame<'_>) -> Rect {
        let area = area.intersection(self.area());
        if area.is_empty() {
            return area;
        }
        let (x, y) = f.padding.unwrap_or((self.design.padding.into(), 0));
        let kind = f.border.unwrap_or(self.design.border);
        let mut block = Block::new().padding(Padding::symmetric(x, y));
        if kind != Border::None {
            block = block
                .borders(f.edges)
                .border_style(self.style(if f.active { Role::Active } else { Role::Border }))
                .title_style(self.style(if f.active { Role::Accent } else { Role::Body }));
            block = match kind {
                Border::Double => block.border_type(BorderType::Double),
                Border::Heavy => block.border_type(BorderType::Thick),
                Border::Rounded => block.border_type(BorderType::Rounded),
                Border::Ascii => block.border_set(border::Set {
                    top_left: "+",
                    top_right: "+",
                    bottom_left: "+",
                    bottom_right: "+",
                    vertical_left: "|",
                    vertical_right: "|",
                    horizontal_top: "-",
                    horizontal_bottom: "-",
                }),
                _ => block,
            };
            if let Some(glyphs) = f.glyphs {
                block = block.border_set(glyphs);
            }
            if !f.title.is_empty() && f.edges.contains(Borders::TOP) {
                block = block.title(format!(" {} ", plain(f.title)));
            }
            if !f.footer.is_empty() && f.edges.contains(Borders::BOTTOM) {
                block = block.title_bottom(format!(" {} ", plain(f.footer)));
            }
        }
        let inner = block.inner(area);
        block.render(area, &mut self.buffer);
        inner
    }

    /// Draw an existing Ratatui widget in the intersection with this surface.
    pub fn widget(&mut self, area: Rect, widget: impl Widget) {
        let area = area.intersection(self.area());
        if !area.is_empty() {
            widget.render(area, &mut self.buffer);
        }
    }

    /// Draw a stateful widget without transferring ownership of its state.
    pub fn stateful<W: StatefulWidget>(&mut self, area: Rect, widget: W, state: &mut W::State) {
        let area = area.intersection(self.area());
        if !area.is_empty() {
            widget.render(area, &mut self.buffer, state);
        }
    }

    /// Isolate drawing in local coordinates. Works for nested panes and overlays.
    pub fn region(&mut self, area: Rect, draw: impl FnOnce(&mut Canvas)) {
        let area = area.intersection(self.area());
        if area.is_empty() {
            return;
        }
        // Keep a single local-coordinate scratch grid per nesting depth. The
        // ordinary absolute-coordinate path (frame + widgets) needs no copy.
        let mut child = match self.scratch.take() {
            Some(mut child)
                if child.area().width == area.width && child.area().height == area.height =>
            {
                child.design = self.design.clone();
                child.clear(child.area());
                child
            }
            _ => {
                let Ok(child) = Self::try_sized(
                    area.width.into(),
                    area.height.into(),
                    self.design.clone(),
                    area.area() as usize,
                ) else {
                    return;
                };
                Box::new(child)
            }
        };
        draw(&mut child);
        let w = usize::from(area.width);
        let stride = usize::from(self.area().width);
        for y in 0..usize::from(area.height) {
            let n = (usize::from(area.y) + y) * stride + usize::from(area.x);
            self.buffer.content[n..n + w].clone_from_slice(&child.buffer.content[y * w..y * w + w]);
        }
        self.scratch = Some(child);
    }

    /// Visit only the visible indices, with one row per item.
    pub fn rows(
        &mut self,
        area: Rect,
        viewport: Viewport,
        len: usize,
        mut draw: impl FnMut(&mut Self, usize, Rect),
    ) {
        let area = area.intersection(self.area());
        if area.width == 0 {
            return;
        }
        for (i, index) in viewport.range(len, area.height.into()).enumerate() {
            draw(
                self,
                index,
                Rect::new(area.x, area.y + i as u16, area.width, 1),
            );
        }
    }
}
