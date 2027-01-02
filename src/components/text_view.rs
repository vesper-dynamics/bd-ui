//! Storage-independent text views. A source supplies one logical line and its absolute
//! byte offset on demand. All drawing, selection and hit tests use the same cell map.
use crate::{Canvas, Position, Rect, Role};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// Adapter for ropes, immutable snapshots and generated content.
pub trait Lines {
    /// Count including the final empty line when the document ends in LF.
    fn lines(&self) -> usize;
    /// One-based number for the gutter, including any hidden lines.
    fn number(&self, row: usize) -> usize {
        row.saturating_add(1)
    }
    /// Absolute UTF-8 byte offset and content without LF.
    fn line(&self, index: usize) -> Option<(usize, &str)>;
}

/// Sparse decorations in absolute byte coordinates. Later spans take precedence.
pub struct Span {
    /// Half-open byte range.
    pub range: Range<usize>,
    /// Style of intersecting graphemes.
    pub role: Role,
}
/// Caret and selection can be drawn independently for inactive panes.
#[derive(Default)]
pub struct Marks<'a> {
    /// Absolute caret byte position when focused.
    pub caret: Option<usize>,
    /// Normalized absolute selection.
    pub selection: Range<usize>,
    /// Caller-provided highlights, diagnostics or syntax.
    pub spans: &'a [Span],
}
struct Row {
    line: usize,
    start: usize,
    end: usize,
    cells: Vec<(u16, usize)>,
}
/// Per-pane layout and hit map. Repaint after every resize or document mutation.
pub struct TextView {
    /// First logical line.
    pub first: usize,
    /// Soft-wrapped rows hidden above the viewport within that line.
    pub skip: usize,
    /// Horizontal cell offset in unwrapped mode.
    pub left: usize,
    /// Wrap extended graphemes at the pane width.
    pub wrap: bool,
    /// Include one-based line numbers.
    pub numbers: bool,
    /// Tab stop interval, clamped to 1–32 cells.
    pub tab: usize,
    area: Rect,
    rows: Vec<Row>,
}
impl Default for TextView {
    fn default() -> Self {
        Self {
            first: 0,
            skip: 0,
            left: 0,
            wrap: true,
            numbers: true,
            tab: 4,
            area: Rect::default(),
            rows: vec![],
        }
    }
}
fn size(g: &str, x: usize, tab: usize) -> usize {
    if g == "\t" {
        tab - x % tab
    } else {
        g.width().max(1)
    }
}
impl TextView {
    fn gutter(&self, area: Rect, count: usize) -> u16 {
        let digits = count.max(1).ilog10() as u16 + 2;
        if self.numbers && area.width > digits + 1 {
            digits
        } else {
            0
        }
    }
    /// Map a click to a grapheme start or the end of the painted line.
    pub fn hit(&self, p: Position) -> Option<usize> {
        if !self.area.contains(p) {
            return None;
        }
        let row = self.rows.get(usize::from(p.y - self.area.y))?;
        if p.x < row.cells.first().map_or(self.area.right(), |c| c.0) {
            return Some(row.start);
        }
        Some(
            row.cells
                .iter()
                .find(|(end, _)| p.x < *end)
                .map_or(row.end, |c| c.1),
        )
    }
    /// Logical line under a physical display row.
    pub fn line_at(&self, y: u16) -> Option<usize> {
        Some(
            self.rows
                .get(usize::from(y.checked_sub(self.area.y)?))?
                .line,
        )
    }
    /// Bring a logical line and byte column into view, without moving an already visible caret.
    pub fn reveal(&mut self, area: Rect, source: &impl Lines, line: usize, col: usize) {
        let Some((_, s)) = source.line(line) else {
            return;
        };
        let w = usize::from(
            area.width - self.gutter(area, source.number(source.lines().saturating_sub(1))),
        )
        .max(1);
        let h = usize::from(area.height).max(1);
        let tab = self.tab.clamp(1, 32);
        let (mut x, mut row) = (0usize, 0usize);
        for (i, g) in s.grapheme_indices(true) {
            let mut n = size(g, x, tab);
            if self.wrap && x + n > w && x != 0 {
                row += 1;
                x = 0;
                n = size(g, x, tab);
            }
            if i >= col {
                break;
            }
            x += n.min(if self.wrap { w } else { usize::MAX });
        }
        if self.wrap && col >= s.len() && x >= w {
            row += 1;
        }
        if !self.wrap {
            self.skip = 0;
            self.left = self.left.min(x).max((x + 2).saturating_sub(w).min(x));
        } else {
            self.left = 0;
        }
        if line < self.first || line == self.first && row < self.skip {
            self.first = line;
            self.skip = row;
            return;
        }
        // Walk backwards only until we have enough visual rows. Never scan the prefix
        // of a large document merely to find the bottom of the viewport.
        let mut room = h - 1;
        let mut i = line;
        let mut visual = row;
        loop {
            if i == self.first && visual.saturating_sub(self.skip) <= room {
                return;
            }
            if visual >= room {
                self.first = i;
                self.skip = visual - room;
                return;
            }
            room -= visual + 1;
            if i == 0 {
                self.first = 0;
                self.skip = 0;
                return;
            }
            i -= 1;
            visual = 0;
            if self.wrap
                && let Some((_, text)) = source.line(i)
            {
                let mut col = 0;
                for g in text.graphemes(true) {
                    if col > 0 && col + size(g, col, tab) > w {
                        visual += 1;
                        col = 0;
                    }
                    col += size(g, col, tab).min(w);
                }
                if col == w {
                    visual += 1
                }
            }
        }
    }
    /// Scroll by logical lines, preserving horizontal position.
    pub fn scroll(&mut self, delta: isize, len: usize) {
        self.first = self
            .first
            .saturating_add_signed(delta)
            .min(len.saturating_sub(1));
        self.skip = 0;
    }
    /// Paint visible logical lines and record physical hit targets. LF has a trailing
    /// caret cell, including a continuation row at an exact soft-wrap boundary.
    pub fn paint(&mut self, c: &mut Canvas, area: Rect, source: &impl Lines, marks: Marks<'_>) {
        let a = area.intersection(c.area());
        self.area = a;
        self.rows.clear();
        if a.is_empty() {
            return;
        }
        let gutter = self.gutter(a, source.number(source.lines().saturating_sub(1)));
        let w = usize::from(a.width - gutter);
        let origin = a.x + gutter;
        let tab = self.tab.clamp(1, 32);
        self.first = self.first.min(source.lines().saturating_sub(1));
        let left = if self.wrap { 0 } else { self.left };
        let mut skip = if self.wrap { self.skip } else { 0 };
        let mut y = a.y;
        for line in self.first..source.lines() {
            if y >= a.bottom() {
                break;
            }
            let Some((start, s)) = source.line(line) else {
                break;
            };
            let mut x = 0;
            let mut first = true;
            for (i, g) in s.grapheme_indices(true).chain([(s.len(), "")]) {
                let byte = start + i;
                let mut n = size(g, x, tab);
                if self.wrap && x > 0 && x + n > w {
                    if skip == 0 {
                        y += 1;
                    } else {
                        skip -= 1;
                    }
                    x = 0;
                    n = size(g, 0, tab);
                    first = false;
                }
                if y >= a.bottom() {
                    return;
                }
                if x == 0 && skip == 0 {
                    if first && gutter > 0 {
                        c.text(
                            a.x.into(),
                            y.into(),
                            gutter.into(),
                            &format!(
                                "{:>width$} ",
                                source.number(line),
                                width = usize::from(gutter - 1)
                            ),
                            Role::Gutter,
                        );
                    }
                    self.rows.push(Row {
                        line,
                        start: byte,
                        end: byte,
                        cells: vec![],
                    });
                }
                if self.wrap {
                    n = n.min(w);
                }
                if skip == 0 && x >= left {
                    if x - left + n > w {
                        if g == "\t" || w == 1 {
                            n = w - (x - left);
                        } else {
                            break;
                        }
                        if n == 0 {
                            break;
                        }
                    }
                    let pos = origin + (x - left) as u16;
                    let selected = marks.selection.contains(&byte);
                    let span = marks
                        .spans
                        .iter()
                        .rev()
                        .find(|s| s.range.start < byte + g.len().max(1) && byte < s.range.end);
                    let role = if marks.caret == Some(byte) {
                        Role::Caret
                    } else if selected && span.is_some() {
                        Role::FocusMatch
                    } else if selected {
                        Role::Focus
                    } else {
                        span.map_or(Role::Body, |s| s.role)
                    };
                    let symbol = if g.is_empty() || g == "\t" || g.width() == 0 {
                        " "
                    } else if g.width() > w {
                        "�"
                    } else {
                        g
                    };
                    if g == "\t" {
                        c.fill(pos.into(), y.into(), n, role)
                    } else {
                        c.text(pos.into(), y.into(), n, symbol, role);
                    }
                    if let Some(row) = self.rows.last_mut() {
                        if row.cells.is_empty() {
                            row.start = byte
                        }
                        row.cells.push((pos + n as u16, byte));
                        row.end = byte + g.len();
                    }
                }
                x += n;
            }
            if skip > 0 {
                self.skip = 0;
                self.paint(c, a, source, marks);
                return;
            } else {
                y += 1;
            }
        }
    }
}

/// Why hidden ranges do not form a valid projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoldError {
    /// A range hides no lines.
    Empty,
    /// Ranges overlap or are not ascending.
    Order,
    /// A range ends beyond the document.
    Bounds,
}
impl std::fmt::Display for FoldError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "empty fold range",
            Self::Order => "fold ranges overlap or are out of order",
            Self::Bounds => "fold range is outside the document",
        })
    }
}
impl std::error::Error for FoldError {}

/// Project ordered hidden logical line ranges without copying document text.
/// Rebuild from rebased fold anchors when the snapshot changes.
pub struct Folded<'a, L> {
    source: &'a L,
    // First visible index after each fold, cumulative hidden lines.
    skips: Vec<(usize, usize)>,
    len: usize,
}
impl<'a, L: Lines> Folded<'a, L> {
    /// Supply ascending, disjoint, nonempty ranges in original logical lines.
    pub fn try_new(
        source: &'a L,
        hidden: impl IntoIterator<Item = Range<usize>>,
    ) -> Result<Self, FoldError> {
        let mut skips = vec![];
        let mut last = 0;
        let mut count = 0;
        for range in hidden {
            if range.is_empty() {
                return Err(FoldError::Empty);
            }
            if range.start < last {
                return Err(FoldError::Order);
            }
            if range.end > source.lines() {
                return Err(FoldError::Bounds);
            }
            last = range.end;
            let index = range.start - count;
            count += range.len();
            skips.push((index, count));
        }
        Ok(Self {
            source,
            skips,
            len: source.lines() - count,
        })
    }
    /// Translate a visible line to the unfolded document.
    pub fn original(&self, row: usize) -> Option<usize> {
        if row >= self.len {
            return None;
        }
        let n = self.skips.partition_point(|&(i, _)| i <= row);
        Some(row + if n == 0 { 0 } else { self.skips[n - 1].1 })
    }
}
impl<L: Lines> Lines for Folded<'_, L> {
    fn lines(&self) -> usize {
        self.len
    }
    fn line(&self, row: usize) -> Option<(usize, &str)> {
        self.source.line(self.original(row)?)
    }
    fn number(&self, row: usize) -> usize {
        self.original(row).map_or(0, |i| self.source.number(i))
    }
}
