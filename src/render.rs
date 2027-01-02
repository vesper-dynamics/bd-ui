//! Render a bounded, centered panel into memory. No backend or terminal lease.
use crate::theme::RenderTheme;
use crate::{List, Theme, plain};
use ratatui_core::{buffer::Buffer, layout::Rect, style::Style, widgets::Widget};
use ratatui_widgets::{
    block::Block,
    borders::BorderType,
    paragraph::{Paragraph, Wrap},
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// A complete transient frame with zero-based terminal offsets.
pub struct Panel {
    /// Horizontal origin.
    pub left: u16,
    /// Vertical origin.
    pub top: u16,
    /// Cells including the border. No user-provided control sequences.
    pub buffer: Buffer,
}

fn put(buf: &mut Buffer, y: u16, text: &str, style: Style) {
    buf.set_stringn(2, y, text, buf.area.width.saturating_sub(4) as usize, style);
}

pub(crate) fn clip(s: &str, width: usize) -> String {
    if s.width() <= width {
        return s.to_owned();
    }
    let mut remaining = width.saturating_sub(1);
    let mut result = String::new();
    for g in s.graphemes(true) {
        if g.width() > remaining {
            break;
        }
        remaining -= g.width();
        result.push_str(g);
    }
    result.push('…');
    result
}

pub(crate) fn tail(s: &str, width: usize) -> String {
    if s.width() <= width {
        return s.to_owned();
    }
    let mut remaining = width.saturating_sub(1);
    let mut start = s.len();
    for (offset, g) in s.grapheme_indices(true).rev() {
        if g.width() > remaining {
            break;
        }
        start = offset;
        remaining -= g.width();
    }
    format!("…{}", &s[start..])
}

impl<T> List<T> {
    fn draw_rows(&self, buf: &mut Buffer, theme: Theme, visible: usize) {
        let p = theme.palette();
        let full_width = buf.area.width as usize - 6;
        let first = self
            .cursor
            .saturating_sub(visible / 2)
            .min(self.matches.hits().len().saturating_sub(visible));
        for (slot, (id, m)) in self
            .matches
            .hits()
            .iter()
            .skip(first)
            .take(visible)
            .enumerate()
        {
            let row = 1 + slot as u16;
            let selected = slot + first == self.cursor;
            let style = if selected { p.selected } else { p.base };
            let area = Rect::new(2, row, buf.area.width - 4, 1);
            buf.set_style(area, style);
            let item = &self.items[*id];
            let width = if m.similarity.is_some() && full_width >= 32 {
                full_width - 6
            } else {
                full_width
            };
            let label_width = if item.value.is_empty() {
                width
            } else {
                (width * 2 / 5).min(28)
            };
            let label = clip(&item.label, label_width);
            let marker = if selected { "› " } else { "  " };
            put(buf, row, &format!("{marker}{label}"), style);
            let right = label_width + 2;
            if !item.value.is_empty() {
                let value = clip(&item.value, width.saturating_sub(right));
                buf.set_string(4 + right as u16, row, &value, style);
            }
            if let Ok(query) = &self.filter
                && !self.query.is_empty()
            {
                let text = item.text();
                let ranges = query.highlights(&text);
                for (byte, g) in text.grapheme_indices(true) {
                    if !ranges.iter().any(|r| r.contains(&byte)) {
                        continue;
                    }
                    let x = if byte < item.label.len() {
                        if byte >= label.len()
                            || !label.get(byte..).is_some_and(|s| s.starts_with(g))
                        {
                            continue;
                        }
                        item.label[..byte].width()
                    } else if let Some(pos) = byte.checked_sub(item.label.len() + 2) {
                        right + item.value[..pos].width()
                    } else {
                        continue;
                    };
                    if x < width && buf[(4 + x as u16, row)].symbol() == g {
                        buf[(4 + x as u16, row)].set_style(p.highlight);
                    }
                }
            }
            if let Some(n) = m.similarity
                && full_width >= 32
            {
                let pos = buf.area.width - 7;
                buf.set_string(pos, row, format!("{n:>3}%"), style);
            }
        }
    }
}

/// Optional parts of a rendered [`List`]. The default shows only the list.
#[derive(Clone, Copy, Debug, Default)]
pub struct ListOptions<'a> {
    /// Title prefix naming the application.
    pub application: &'a str,
    /// Label and value of a form field that takes input focus over the filter.
    /// The value is a preview until the host commits the edit.
    pub field: Option<(&'a str, &'a str)>,
    /// Alert that replaces the selected item's detail. Empty shows the detail.
    pub message: &'a str,
}

/// Draw a list as a bounded, centered panel.
pub fn render<T>(
    list: &List<T>,
    size: (u16, u16),
    theme: Theme,
    options: ListOptions<'_>,
) -> Panel {
    let ListOptions {
        application,
        field,
        message,
    } = options;
    let brand = if application.is_empty() {
        String::new()
    } else {
        format!("{}  /  ", plain(application))
    };
    let (cols, rows) = size;
    let w = cols.saturating_sub(1).min(86);
    let h = rows.min((list.items.len().min(15) as u16 + 6).max(12));
    let area = Rect::new(0, 0, w, h);
    let mut buf = Buffer::empty(area);
    let p = theme.palette();
    if w < 32 || h < 10 {
        if w > 0 && h > 0 {
            buf.set_stringn(0, 0, "Resize · Esc closes", w as usize, p.accent);
        }
    } else {
        Block::bordered()
            .border_type(BorderType::Rounded)
            .style(p.base)
            .border_style(p.accent)
            .title(format!(" ◆ {brand}{} ", list.title))
            .render(area, &mut buf);
        let width = w as usize - 4;
        let available = h - 6;
        let count = list.matches.hits().len();
        let index = if count == 0 { 0 } else { list.cursor + 1 };
        let counter = format!("{index}/{count}");
        let input = h - 5;
        if let Some((label, value)) = field {
            let name = clip(&plain(label), width / 2);
            let value = tail(&plain(value), width - name.width() - 4);
            put(&mut buf, input, &format!("{name}  {value}▏"), p.accent);
        } else {
            let text = tail(&list.query, width - counter.len() - 10);
            put(&mut buf, input, &format!("Filter  {text}▏"), p.accent);
            buf.set_string(w - 2 - counter.len() as u16, input, counter, p.accent);
        }
        if count == 0 {
            put(
                &mut buf,
                3,
                list.filter
                    .as_ref()
                    .err()
                    .copied()
                    .unwrap_or("No matches · Ctrl+U clear"),
                p.alert,
            );
        } else {
            list.draw_rows(&mut buf, theme, available.into());
        }
        let selected = list.selected_id().and_then(|id| list.items.get(id));
        let hint = if field.is_some() && width < 38 {
            "Enter  ^U clear  Esc back"
        } else if field.is_some() {
            "Enter accept   Ctrl+U clear   Esc back"
        } else if width >= 60 {
            "↑↓ move   Enter choose   Esc back   Ctrl+S apply   ^C cancel"
        } else {
            "↑↓  Enter  Esc  ^S apply  ^C"
        };
        let (detail, style) = if message.is_empty() {
            (
                selected.map_or("", |item| item.detail.as_str()).to_string(),
                p.muted,
            )
        } else {
            (plain(message), p.alert)
        };
        Paragraph::new(detail)
            .style(style)
            .wrap(Wrap { trim: false })
            .render(Rect::new(2, h - 4, w - 4, 2), &mut buf);
        put(&mut buf, h - 2, hint, p.accent);
    }
    Panel {
        left: cols.saturating_sub(w) / 2,
        top: rows.saturating_sub(h) / 2,
        buffer: buf,
    }
}
