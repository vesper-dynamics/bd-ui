//! Framed regions, clipped child canvases and lazy rows.
use crate::{Border, Borders, Canvas, Rect, Role, Viewport, plain};
use ratatui_core::{
    symbols::border,
    widgets::{StatefulWidget, Widget},
};
use ratatui_widgets::{
    block::{Block, Padding},
    borders::BorderType,
};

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
                let Ok(child) = Self::within(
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
