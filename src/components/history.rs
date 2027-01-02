//! Bottom-up history picker. The editor owns ranking, navigation and recall.
//! This view only receives the currently visible subset of the snapshot.
use crate::appearance::cell_style::{Palette, RenderTheme};
use crate::{Panel, Theme, plain, render::panel::tail};
use ratatui_core::{buffer::Buffer, layout::Rect, widgets::Widget};
use ratatui_widgets::{block::Block, borders::BorderType};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// A command, completion metadata and matches in original UTF-8 coordinates.
pub struct HistoryRow<'a> {
    /// Full command, including any tabs and line breaks.
    pub command: &'a str,
    /// Directory at execution time.
    pub directory: &'a str,
    /// Process exit status.
    pub status: u8,
    /// Measured runtime in milliseconds.
    pub elapsed_ms: u64,
    /// Word similarity from an explicit threshold term.
    pub similarity: Option<u8>,
    /// Whether Enter would recall this command.
    pub selected: bool,
    /// Matched byte ranges, sorted by starting offset.
    pub highlights: &'a [Range<usize>],
}

/// The visible part of a ranked history snapshot.
#[derive(Clone, Copy)]
pub struct HistoryPicker<'a> {
    /// Current filter text.
    pub query: &'a str,
    /// Filter problem to show in place of an empty result.
    pub error: Option<&'a str>,
    /// Number of matches, including those outside `rows`.
    pub total: usize,
    /// Row slots reserved by [`HistoryPicker::capacity`].
    pub slots: usize,
    /// Visible matches, with the last one next to the filter.
    pub rows: &'a [HistoryRow<'a>],
}
impl HistoryPicker<'_> {
    /// Size the picker once per snapshot so the input stays put as matches disappear.
    pub fn capacity((width, height): (u16, u16), entries: usize) -> usize {
        if width < 5 {
            return 0;
        }
        usize::from((height / 3).clamp(2, 10).min(height.saturating_sub(4))).min(entries.max(2))
    }

    /// Build a history panel above the parked prompt. The last usable cell
    /// after the query belongs to the visible caret, even on narrow terminals.
    pub fn render(&self, size: (u16, u16), theme: Theme) -> Panel {
        let Self {
            query,
            error,
            total,
            slots,
            rows,
        } = *self;
        let w = size.0.saturating_sub(1).min(116);
        let h = size
            .1
            .saturating_sub(1)
            .max(1)
            .min(slots.min(10) as u16 + 3)
            .min(size.1);
        let area = Rect::new(0, 0, w, h);
        let mut buf = Buffer::empty(area);
        if h == 0 || w == 0 {
            return Panel {
                left: 0,
                top: 0,
                buffer: buf,
            };
        }
        let p = theme.palette();
        let framed = h >= 4 && w >= 16;
        let (x, y) = if framed {
            let title = if w >= 61 {
                " ◆ History   ↑↓ move   Enter recall   Esc cancel "
            } else {
                " ◆ History "
            };
            Block::bordered()
                .border_type(BorderType::Rounded)
                .style(p.base)
                .border_style(p.accent)
                .title(title)
                .render(area, &mut buf);
            (2, h - 2)
        } else {
            (0, h - 1)
        };
        let available = w.saturating_sub(2 * x) as usize;
        if available > 0 && y > u16::from(framed) {
            if slots == 0 {
                buf.set_stringn(x, y - 1, "Resize · Esc closes", available, p.alert);
            } else if rows.is_empty() {
                let reason = error.unwrap_or(if query.is_empty() {
                    "No recalled commands"
                } else {
                    "No matches · Ctrl+U clear"
                });
                buf.set_stringn(x, y - 1, plain(reason), available, p.alert);
            } else {
                for (slot, row) in rows
                    .iter()
                    .rev()
                    .take((y - u16::from(framed)) as usize)
                    .enumerate()
                {
                    paint(&mut buf, y - 1 - slot as u16, x, available, row, &p);
                }
            }
        }
        let label = if available >= 16 {
            "Search  "
        } else if available >= 4 {
            "› "
        } else {
            ""
        };
        let counter = if available >= 32 {
            format!("{total} result{}", if total == 1 { "" } else { "s" })
        } else {
            String::new()
        };
        let room = available.saturating_sub(label.width() + counter.width() + 2);
        let text = if room == 0 {
            String::new()
        } else {
            tail(&plain(query), room)
        };
        let input = format!("{label}{text}▏");
        if available > 0 {
            buf.set_stringn(x, y, &input, available, p.accent);
            if !counter.is_empty() {
                buf.set_string(w - x - counter.width() as u16, y, counter, p.muted);
            }
        }
        Panel {
            left: 0,
            top: 0,
            buffer: buf,
        }
    }
}

fn paint(buf: &mut Buffer, y: u16, x: u16, width: usize, row: &HistoryRow<'_>, p: &Palette) {
    if width < 4 {
        return;
    }
    let style = if row.selected { p.selected } else { p.base };
    buf.set_style(Rect::new(x, y, width as u16, 1), style);
    let marker = if row.selected { "› " } else { "  " };
    let status = if width < 22 {
        String::new()
    } else if row.status == 0 {
        "  ✓ ".into()
    } else {
        format!("{:>3} ", row.status)
    };
    let score = if width >= 28 {
        row.similarity
            .map_or_else(String::new, |n| format!("{n:>3}% "))
    } else {
        String::new()
    };
    let prefix = format!("{marker}{status}{score}");
    buf.set_string(x, y, &prefix, style);
    if row.status != 0 && !status.is_empty() {
        buf.set_string(x + 2, y, status, style.fg(p.alert.fg.unwrap_or_default()));
    }
    let side = if width >= 68 { width / 3 } else { 0 };
    if side > 0 {
        let elapsed = format!("{} ms", row.elapsed_ms);
        let dir = tail(
            &plain(row.directory),
            side.saturating_sub(elapsed.len() + 3).max(1),
        );
        let text = format!("{dir}  {elapsed}");
        let muted = if row.selected { style } else { p.muted };
        buf.set_stringn(x + (width - side) as u16, y, text, side, muted);
    }
    let start = x + prefix.width() as u16;
    let end = x + (width - side) as u16;
    let mut col = start;
    // Choose a small left context for late matches without breaking a
    // grapheme or changing the coordinates of later highlights.
    let anchor = row
        .highlights
        .first()
        .map_or(0, |r| r.start.min(row.command.len()));
    let skip = if anchor > 0 && row.command.width() > usize::from(end - start) {
        row.command
            .grapheme_indices(true)
            .take_while(|(i, _)| *i < anchor)
            .map(|(i, _)| i)
            .last()
            .unwrap_or(0)
    } else {
        0
    };
    let offset = row.command[..skip]
        .grapheme_indices(true)
        .rev()
        .nth(usize::from(end - start) / 6)
        .map_or(0, |(i, _)| i);
    if offset > 0 {
        buf.set_string(col, y, "…", style);
        col += 1;
    }
    for (i, g) in row.command[offset..].grapheme_indices(true) {
        let byte = offset + i;
        let glyph = match g {
            "\n" | "\r\n" => "↵",
            "\t" => " ",
            _ if g.chars().any(|c| {
                c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
            }) =>
            {
                "�"
            }
            _ => g,
        };
        let cells = glyph.width() as u16;
        if col >= end {
            break;
        }
        if col + cells > end || (col + cells == end && byte + g.len() < row.command.len()) {
            buf.set_string(col, y, "…", style);
            break;
        }
        let matched = row
            .highlights
            .iter()
            .any(|r| r.start < byte + g.len() && r.end > byte);
        let color = if matched {
            style.patch(p.highlight)
        } else {
            style
        };
        if cells > 0 {
            buf.set_string(col, y, glyph, color);
        }
        col += cells;
    }
}
