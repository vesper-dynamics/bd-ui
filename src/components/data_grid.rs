//! Column layout, sorting preferences and selection for virtual tables.
use crate::{Canvas, Rect, Role, plain};
use std::collections::BTreeSet;
use unicode_width::UnicodeWidthStr;

/// Fixed width column. Zero width fills remaining space.
#[derive(Clone, Copy)]
pub struct Column<'a> {
    /// Header label.
    pub title: &'a str,
    /// Requested width in cells, excluding the separator.
    pub width: u16,
    /// Align numbers to the right.
    pub right: bool,
}
impl<'a> Column<'a> {
    /// Left-aligned text.
    pub fn text(title: &'a str, width: u16) -> Self {
        Self {
            title,
            width,
            right: false,
        }
    }
    /// Right-aligned value.
    pub fn number(title: &'a str, width: u16) -> Self {
        Self {
            title,
            width,
            right: true,
        }
    }
}
/// Persistent preferences independent of data order.
pub struct DataGrid<K> {
    /// First visible column.
    pub first: usize,
    /// Ordered (column, descending) sort keys. The data source applies comparison.
    pub sort: Vec<(usize, bool)>,
    /// Optional persistent selected IDs, independent of the live cursor.
    pub marked: BTreeSet<K>,
    widths: Vec<(usize, u16)>,
    headers: Vec<(usize, Rect)>,
}
impl<K> Default for DataGrid<K> {
    fn default() -> Self {
        Self {
            first: 0,
            sort: vec![],
            marked: BTreeSet::new(),
            widths: vec![],
            headers: vec![],
        }
    }
}
impl<K: Ord> DataGrid<K> {
    /// Toggle a selection by stable key.
    pub fn toggle(&mut self, key: K) {
        if !self.marked.remove(&key) {
            self.marked.insert(key);
        }
    }
    /// Toggle direction or add a tie breaker.
    pub fn order(&mut self, col: usize, extend: bool) {
        let descending = self.sort.iter().find(|e| e.0 == col).is_some_and(|e| !e.1);
        if !extend {
            self.sort.clear();
        }
        if let Some(old) = self.sort.iter_mut().find(|e| e.0 == col) {
            old.1 = descending
        } else {
            self.sort.push((col, descending))
        }
    }
    /// Set a width or return to proportional sizing with zero.
    pub fn resize(&mut self, col: usize, width: u16) {
        self.widths.retain(|e| e.0 != col);
        self.widths.push((col, width));
    }
    /// Header geometry for hit testing and custom row painting.
    pub fn headers(&self) -> &[(usize, Rect)] {
        &self.headers
    }
    /// Draw the sticky header and only the requested visible records. Each cell
    /// receives a zero-based visible row and the original column index.
    pub fn paint(
        &mut self,
        c: &mut Canvas,
        area: Rect,
        columns: &[Column<'_>],
        rows: usize,
        mut cell: impl FnMut(usize, usize) -> (String, Role),
    ) {
        self.headers.clear();
        let a = area.intersection(c.area());
        if a.is_empty() {
            return;
        }
        let width = |i: usize| {
            self.widths
                .iter()
                .find(|e| e.0 == i)
                .map_or(columns[i].width, |e| e.1)
        };
        let first = self.first.min(columns.len().saturating_sub(1));
        let mut flex = 0;
        let mut free = a.width;
        for i in first..columns.len() {
            if i > first {
                free = free.saturating_sub(1)
            }
            let w = width(i);
            if w == 0 {
                flex += 1u32
            }
            free = free.saturating_sub(w);
        }
        let mut x = a.x;
        for (i, col) in columns.iter().enumerate().skip(first) {
            if x >= a.right() {
                break;
            }
            let mut w = width(i);
            if w == 0 {
                w = ((u32::from(free) / flex) as u16).max(1);
                flex -= 1;
                free = free.saturating_sub(w);
            }
            w = w.min(a.right() - x);
            let rect = Rect::new(x, a.y, w, 1);
            self.headers.push((i, rect));
            let sort = self.sort.iter().find(|t| t.0 == i);
            let arrow = sort.map_or("", |t| if t.1 { "-" } else { "+" });
            c.label(
                rect,
                &format!("{arrow}{}", col.title),
                if sort.is_some() {
                    Role::Accent
                } else {
                    Role::Muted
                },
            );
            for n in 0..rows.min(usize::from(a.height - 1)) {
                let (value, role) = cell(n, i);
                let pad = if col.right {
                    usize::from(w).saturating_sub(plain(&value).width())
                } else {
                    0
                };
                let y = usize::from(a.y) + 1 + n;
                c.fill(x.into(), y, w.into(), role);
                c.text(usize::from(x) + pad, y, usize::from(w) - pad, &value, role);
            }
            x = x.saturating_add(w).saturating_add(1);
        }
    }
}
