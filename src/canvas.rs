//! A bounded cell surface for independent application views.
use crate::{
    Panel, Role, Theme, plain,
    render::{clip, tail},
    theme::style,
};
use bd_search::Query;
use ratatui_core::{buffer::Buffer, layout::Rect};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// A display-sized grid with safe, zero-based, cell-width-aware text.
pub struct Canvas {
    pub(crate) design: crate::Design,
    pub(crate) buffer: Buffer,
    pub(crate) scratch: Option<Box<Canvas>>,
}

impl Canvas {
    /// Bound the allocation even for nonsensical terminal sizes.
    pub fn new(width: usize, height: usize, theme: Theme) -> Self {
        Self::styled(width, height, theme.into())
    }

    /// Build a surface from an already resolved appearance snapshot.
    pub fn styled(width: usize, height: usize, design: crate::Design) -> Self {
        if (width > 360 || height > 120)
            && let Ok(c) = Self::try_sized(width, height, design.clone(), crate::surface::CELLS)
        {
            return c;
        }
        let area = Rect::new(
            0,
            0,
            width.clamp(1, 360) as u16,
            height.clamp(1, 120) as u16,
        );
        let mut buffer = Buffer::empty(area);
        buffer.set_style(area, style(&design, Role::Body));
        Self {
            design,
            buffer,
            scratch: None,
        }
    }

    /// Resolve a role for use in a custom widget.
    pub fn style(&self, role: Role) -> ratatui_core::style::Style {
        style(&self.design, role)
    }

    /// Bounds of the current surface.
    pub fn area(&self) -> Rect {
        self.buffer.area
    }

    /// Actual bounded column and row counts.
    pub fn size(&self) -> (usize, usize) {
        (
            self.buffer.area.width.into(),
            self.buffer.area.height.into(),
        )
    }

    /// Fill a single horizontal span with styled spaces.
    pub fn fill(&mut self, x: usize, y: usize, width: usize, role: Role) {
        let width = width.min(self.size().0.saturating_sub(x));
        self.text(x, y, width, &" ".repeat(width), role);
    }

    /// Write clipped, untrusted text to a span.
    pub fn text(&mut self, x: usize, y: usize, width: usize, text: &str, role: Role) {
        let width = width.min(self.size().0.saturating_sub(x));
        if width == 0 || y >= self.size().1 {
            return;
        }
        self.buffer.set_stringn(
            x as u16,
            y as u16,
            clip(&plain(text), width),
            width,
            style(&self.design, role),
        );
    }

    /// Keep the end of a field visible as the user types.
    pub fn input(&mut self, x: usize, y: usize, width: usize, text: &str, role: Role) {
        let width = width.min(self.size().0.saturating_sub(x));
        if width > 0 {
            self.text(x, y, width, &tail(&plain(text), width), role);
        }
    }

    /// Draw one searchable field, preserving focus under matching graphemes.
    pub fn matched(
        &mut self,
        x: usize,
        y: usize,
        width: usize,
        text: &str,
        query: &Query,
        focused: bool,
    ) {
        let width = width.min(self.size().0.saturating_sub(x));
        if width == 0 || y >= self.size().1 {
            return;
        }
        let clean = plain(text);
        let hits = query.highlights(&clean);
        let mut offset = x;
        for (i, g) in clip(&clean, width).grapheme_indices(true) {
            let hit = hits.iter().any(|r| r.start < i + g.len() && i < r.end);
            let role = match (focused, hit) {
                (true, true) => Role::FocusMatch,
                (true, false) => Role::Focus,
                (false, true) => Role::Match,
                (false, false) => Role::Body,
            };
            if g.width() > 0 {
                self.buffer.set_stringn(
                    offset as u16,
                    y as u16,
                    g,
                    g.width(),
                    style(&self.design, role),
                );
                offset += g.width();
            }
        }
    }

    /// Draw a relative bar. A zero maximum yields an empty bar.
    pub fn bar(&mut self, x: usize, y: usize, width: usize, value: u64, max: u64) {
        let width = width.min(self.size().0.saturating_sub(x));
        let filled = (u128::from(value.min(max)) * width as u128 / u128::from(max.max(1))) as usize;
        self.text(
            x,
            y,
            filled,
            &(if self.design.ascii { "#" } else { "━" }).repeat(filled),
            Role::Accent,
        );
        self.text(
            x + filled,
            y,
            width - filled,
            &(if self.design.ascii { "-" } else { "─" }).repeat(width - filled),
            Role::Muted,
        );
    }

    /// Finish a frame using the same encoder as inline panels.
    pub fn finish(self) -> Panel {
        Panel {
            left: 0,
            top: 0,
            buffer: self.buffer,
        }
    }
}

#[test]
fn geometry_and_untrusted_cells_are_bounded() {
    let mut c = Canvas::new(8, 2, Theme::Mono);
    c.text(7, 0, 20, "猫abc", Role::Accent);
    c.input(0, 1, 8, "prefix\x07\u{202e}tail", Role::Muted);
    c.text(usize::MAX, 0, 10, "no", Role::Body);
    c.bar(usize::MAX, 1, 10, u64::MAX, 0);
    let lines = c.finish().styled_rows().unwrap();
    assert!(lines[0].contains('…'));
    assert!(lines[1].contains("tail"));
    assert!(!lines.join("").contains(['\x07', '\u{202e}']));
    assert_eq!(Canvas::new(usize::MAX, 0, Theme::Vesper).size(), (360, 1));
}
