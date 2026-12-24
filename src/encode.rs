//! Encode only SGR styles used by the palette. Positioning and
//! synchronized output remain with the shell.
use crate::Panel;
use ratatui_core::style::{Color, Modifier};
use std::fmt::Write;
use unicode_width::UnicodeWidthStr;

impl Panel {
    /// Plain rows for snapshots or a pipe. Skip continuation cells from
    /// wide graphemes and trim trailing padding, preserving empty rows.
    pub fn plain_rows(&self) -> Vec<String> {
        let area = self.buffer.area;
        (area.top()..area.bottom())
            .map(|y| {
                let mut row = String::new();
                let mut x = area.left();
                while x < area.right() {
                    let cell = self.buffer[(x, y)].symbol();
                    if cell.chars().any(char::is_control) {
                        row.push(' ');
                    } else {
                        row.push_str(cell);
                    }
                    x = x.saturating_add(cell.width().clamp(1, 2) as u16);
                }
                row.truncate(row.trim_end().len());
                row
            })
            .collect()
    }

    /// Produce one independent styled string per row, skipping continuation
    /// cells occupied by wide glyphs. No newlines or cursor movement.
    pub fn styled_rows(&self) -> Result<Vec<String>, std::fmt::Error> {
        let area = self.buffer.area;
        let mut rows = Vec::new();
        for y in 0..area.height {
            rows.push(encode(&self.buffer, y)?);
        }
        Ok(rows)
    }
}

pub(crate) fn encode(
    buffer: &ratatui_core::buffer::Buffer,
    y: u16,
) -> Result<String, std::fmt::Error> {
    let area = buffer.area;
    let mut out = String::new();
    let mut active = None;
    let mut x = 0;
    while x < area.width {
        let cell = &buffer[(x, y)];
        let style = (cell.fg, cell.bg, cell.modifier);
        if active != Some(style) {
            active = Some(style);
            out.push_str("\x1b[0");
            for (ink, base) in [(cell.fg, 30), (cell.bg, 40)] {
                match ink {
                    Color::Indexed(n @ 0..=15) => write!(out, ";{}", base + n % 8 + 60 * (n / 8))?,
                    Color::Indexed(n) => write!(out, ";{};5;{n}", base + 8)?,
                    Color::Rgb(r, g, b) => write!(out, ";{};2;{r};{g};{b}", base + 8)?,
                    Color::Reset => {}
                    named => write!(out, ";{}", base + ansi(named))?,
                }
            }
            for (flag, code) in [
                (Modifier::BOLD, 1),
                (Modifier::DIM, 2),
                (Modifier::ITALIC, 3),
                (Modifier::HIDDEN, 8),
                (Modifier::CROSSED_OUT, 9),
                (Modifier::UNDERLINED, 4),
                (Modifier::REVERSED, 7),
            ] {
                if cell.modifier.contains(flag) {
                    write!(out, ";{code}")?;
                }
            }
            out.push('m');
        }
        let symbol = cell.symbol();
        if symbol.chars().any(char::is_control) {
            out.push(' ')
        } else {
            out.push_str(symbol)
        }
        x = x.saturating_add(symbol.width().clamp(1, 2) as u16);
    }
    out.push_str("\x1b[0m");
    Ok(out)
}

pub(crate) fn ansi(color: Color) -> u8 {
    use Color::*;
    match color {
        Black => 0,
        Red => 1,
        Green => 2,
        Yellow => 3,
        Blue => 4,
        Magenta => 5,
        Cyan => 6,
        Gray => 7,
        DarkGray => 60,
        LightRed => 61,
        LightGreen => 62,
        LightYellow => 63,
        LightBlue => 64,
        LightMagenta => 65,
        LightCyan => 66,
        White => 67,
        _ => 0,
    }
}
