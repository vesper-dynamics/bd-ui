//! Bounded editable fields. A paste is one insertion, never a submit event.
use crate::{
    Canvas, Rect, Role,
    render::panel::{clip, tail},
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Accepted input and display policy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FieldKind {
    /// Single line.
    Text,
    /// Multiple lines separated by LF.
    Multiline,
    /// Mask for presentation only. The host still owns secret handling.
    Password,
    /// Unsigned decimal digits. Validate range on commit.
    Number,
}

/// An editable value with grapheme-based selection. No Debug or implicit clipboard.
pub struct Field {
    kind: FieldKind,
    limit: usize,
    text: String,
    cursor: usize,
    anchor: usize,
}
impl Field {
    /// Start empty with a UTF-8 byte ceiling.
    pub fn new(kind: FieldKind, limit: usize) -> Self {
        Self {
            kind,
            limit,
            text: String::new(),
            cursor: 0,
            anchor: 0,
        }
    }
    /// Raw value for the owning application.
    pub fn value(&self) -> &str {
        &self.text
    }
    /// Selected byte range.
    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }
    /// Selected non-secret text, if any.
    pub fn copy(&self) -> Option<&str> {
        (self.kind != FieldKind::Password && self.anchor != self.cursor)
            .then(|| &self.text[self.selection()])
    }
    /// Select the entire value.
    pub fn select_all(&mut self) {
        self.anchor = 0;
        self.cursor = self.text.len();
    }
    /// Move horizontally, optionally extending a selection.
    pub fn move_by(&mut self, delta: isize, extend: bool) {
        let before = self.text[..self.cursor].graphemes(true).count();
        self.cursor = self
            .text
            .grapheme_indices(true)
            .nth(before.saturating_add_signed(delta))
            .map_or(self.text.len(), |(i, _)| i);
        if !extend {
            self.anchor = self.cursor;
        }
    }
    /// Replace selection atomically, rejecting multiline input in single-line controls.
    pub fn insert(&mut self, addition: &str) -> bool {
        let range = self.selection();
        if addition.len() > self.limit - (self.text.len() - range.len())
            || addition.chars().any(|c| {
                (self.kind == FieldKind::Number && !c.is_ascii_digit())
                    || (c.is_control() && !(self.kind == FieldKind::Multiline && c == '\n'))
                    || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            })
        {
            return false;
        }
        let next = range.start + addition.len();
        self.text.replace_range(range, addition);
        // Combining input can join the grapheme on either side of an edit.
        self.cursor = self
            .text
            .grapheme_indices(true)
            .find(|(i, _)| *i >= next)
            .map_or(self.text.len(), |(i, _)| i);
        self.anchor = self.cursor;
        true
    }
    /// Delete selection or one adjacent grapheme.
    pub fn delete(&mut self, backwards: bool) {
        if self.cursor == self.anchor {
            self.move_by(if backwards { -1 } else { 1 }, true);
        }
        self.insert("");
    }
    fn visible(&self, s: &str) -> String {
        if self.kind == FieldKind::Password {
            "•".repeat(s.graphemes(true).count())
        } else {
            s.to_owned()
        }
    }

    /// Render a masked or ordinary value with an optional caret.
    pub fn display(&self, focused: bool) -> String {
        let visible = |s: &str| self.visible(s);
        if !focused {
            return visible(&self.text);
        }
        format!(
            "{}▏{}",
            visible(&self.text[..self.cursor]),
            visible(&self.text[self.cursor..])
        )
    }
}

impl Canvas {
    /// Draw the current line of a field, keeping the caret visible after
    /// horizontal movement. A password never supplies raw text to the grid.
    pub fn field(&mut self, area: Rect, field: &Field, focused: bool, placeholder: &str) {
        let area = area.intersection(self.area());
        if area.is_empty() {
            return;
        }
        let role = if focused { Role::Focus } else { Role::Body };
        self.fill(area.x.into(), area.y.into(), area.width.into(), role);
        if !focused {
            if field.value().is_empty() {
                self.label(area, placeholder, Role::Muted);
            } else {
                let line = field.value().split('\n').next().unwrap_or_default();
                self.label(area, &field.visible(line), role);
            }
            return;
        }

        let before = field.text[..field.cursor]
            .rsplit('\n')
            .next()
            .unwrap_or_default();
        let after = field.text[field.cursor..]
            .split('\n')
            .next()
            .unwrap_or_default();
        let available = usize::from(area.width) - 1;
        let left = if available == 0 {
            String::new()
        } else {
            tail(&field.visible(before), available)
        };
        let free = available.saturating_sub(left.width());
        let right = if free == 0 {
            String::new()
        } else {
            clip(&field.visible(after), free)
        };
        let caret = if self.design.ascii { "|" } else { "▏" };
        self.label(area, &format!("{left}{caret}{right}"), role);
    }
}
