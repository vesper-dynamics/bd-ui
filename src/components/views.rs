//! Compound views for document tools. Providers supply already authorized content.
use crate::{Canvas, Frame, Rect, Role, State, Viewport};
use std::ops::Range;

/// One precomputed line of a unified comparison.
pub enum Diff<'a> {
    /// Unchanged text.
    Context(&'a str),
    /// Removed text.
    Removed(&'a str),
    /// Inserted text.
    Added(&'a str),
    /// A hunk header.
    Header(&'a str),
}
impl Canvas {
    /// Only request visible diff lines. Mark changes with text in every palette.
    pub fn diff<'a>(
        &mut self,
        a: Rect,
        view: Viewport,
        count: usize,
        mut get: impl FnMut(usize) -> Diff<'a>,
    ) {
        self.rows(a, view, count, |c, i, r| {
            let (prefix, text, role) = match get(i) {
                Diff::Context(t) => (" ", t, Role::Body),
                Diff::Removed(t) => ("-", t, Role::Error),
                Diff::Added(t) => ("+", t, Role::Success),
                Diff::Header(t) => ("@", t, Role::Accent),
            };
            c.label(r, &format!("{prefix} {text}"), role)
        });
    }
    /// Document overview. Request one density estimate (0–100) per vertical bucket,
    /// independent of the number of document lines. The marker denotes the viewport.
    pub fn minimap(
        &mut self,
        a: Rect,
        len: usize,
        visible: Range<usize>,
        mut density: impl FnMut(Range<usize>) -> u8,
    ) {
        let a = self.area().intersection(a);
        let n = usize::from(a.height).min(len);
        if n == 0 || a.width == 0 {
            return;
        }
        let edge = |i: usize| (i as u128 * len as u128 / n as u128) as usize;
        for i in 0..n {
            let bucket = edge(i)..edge(i + 1);
            let active = visible.start < bucket.end && bucket.start < visible.end;
            let width = usize::from(a.width - 1) * usize::from(density(bucket).min(100)) / 100;
            let y = usize::from(a.y) + i;
            self.text(
                a.x.into(),
                y,
                1,
                if active { ">" } else { " " },
                Role::Active,
            );
            let glyph = if self.design.ascii { "#" } else { "▪" };
            self.text(
                usize::from(a.x) + 1,
                y,
                width,
                &glyph.repeat(width),
                if active { Role::Focus } else { Role::Muted },
            );
        }
    }
    /// Horizontal breadcrumb path. Return hit rectangles in original order.
    pub fn breadcrumbs(&mut self, a: Rect, items: &[&str]) -> Vec<Rect> {
        let mut x = a.x;
        let mut hits = vec![];
        for (i, item) in items.iter().enumerate() {
            if i > 0 && x < a.right() {
                self.label(Rect::new(x, a.y, 1, a.height), "/", Role::Muted);
                x = x.saturating_add(2)
            }
            if x >= a.right() || a.height == 0 {
                break;
            }
            let len = unicode_width::UnicodeWidthStr::width(crate::plain(item).as_str())
                .min(usize::from(a.right() - x)) as u16;
            let cell = Rect::new(x, a.y, len, 1);
            self.label(
                cell,
                item,
                if i + 1 == items.len() {
                    Role::Active
                } else {
                    Role::Body
                },
            );
            hits.push(cell);
            x = x.saturating_add(len).saturating_add(1);
        }
        hits
    }
    /// Compact drop-down trigger. Pair with popup and Choice for input.
    pub fn dropdown(&mut self, a: Rect, value: &str, state: State) {
        self.label(a, &format!("[ {value} v ]"), state.role(Role::Raised))
    }
    /// Bordered transient notice. The caller schedules dismissal.
    pub fn notice(&mut self, a: Rect, title: &str, message: &str, role: Role) {
        self.clear(a);
        let inner = self.frame(a, Frame::new(title));
        self.label(inner, message, role);
    }
}
