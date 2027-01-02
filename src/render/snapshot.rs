//! Import a bounded, already rendered grid. Never pass the original controls to a terminal.
use crate::{Canvas, Panel, Theme, render::MAX_SURFACE_CELLS};
use ratatui_core::style::{Color, Modifier, Style};
use unicode_width::UnicodeWidthStr;

/// Why rendered rows could not be imported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapshotError {
    /// The grid is empty, or the text or cells exceed their budget.
    Size,
    /// A control character or unsupported escape sequence.
    Control,
    /// Rows do not fit the stated grid.
    Geometry,
}
impl std::fmt::Display for SnapshotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Size => "snapshot size is invalid or over budget",
            Self::Control => "unsupported control in snapshot",
            Self::Geometry => "snapshot rows do not match the grid",
        })
    }
}
impl std::error::Error for SnapshotError {}

/// Parse physical rows such as a visible tmux pane, with optional SGR attributes.
/// Reject everything except printable text, row separators and supported styling.
/// Rows are independent of shell input. Never supply an unbounded output stream.
pub fn parse(text: &str, (cols, rows): (u16, u16)) -> Result<Panel, SnapshotError> {
    if text.len() > 4 * 1024 * 1024 {
        return Err(SnapshotError::Size);
    }
    let mut c =
        Canvas::try_new(cols.into(), rows.into(), Theme::Mono).map_err(|_| SnapshotError::Size)?;
    let mut style = Style::reset();
    let mut lines = text.strip_suffix('\n').unwrap_or(text).split('\n');
    for y in 0..rows {
        let mut line = lines.next().ok_or(SnapshotError::Geometry)?;
        let mut x = 0;
        while !line.is_empty() {
            if let Some(sequence) = line.strip_prefix("\x1b[") {
                let (codes, tail) = sequence.split_once('m').ok_or(SnapshotError::Control)?;
                if codes.len() > 128 || !codes.bytes().all(|b| b.is_ascii_digit() || b == b';') {
                    return Err(SnapshotError::Control);
                }
                style = sgr(style, codes).ok_or(SnapshotError::Control)?;
                line = tail;
            } else {
                let stop = line.find('\x1b').unwrap_or(line.len());
                let run = &line[..stop];
                if stop == 0 || crate::plain(run) != run {
                    return Err(SnapshotError::Control);
                }
                let width = run.width();
                if width > usize::from(cols - x) || width == 0 {
                    return Err(SnapshotError::Geometry);
                }
                c.buffer.set_stringn(x, y, run, width, style);
                x += width as u16;
                line = &line[stop..];
            }
        }
    }
    if lines.next().is_some() {
        return Err(SnapshotError::Geometry);
    }
    Ok(c.finish())
}

fn sgr(mut style: Style, codes: &str) -> Option<Style> {
    let mut iter = codes.split(';').map(|v| {
        if v.is_empty() {
            Some(0)
        } else {
            v.parse::<u8>().ok()
        }
    });
    while let Some(code) = iter.next() {
        use Modifier as M;
        let code = code?;
        style = match code {
            0 => Style::reset(),
            1 => style.add_modifier(M::BOLD),
            2 => style.add_modifier(M::DIM),
            3 => style.add_modifier(M::ITALIC),
            4 => style.add_modifier(M::UNDERLINED),
            7 => style.add_modifier(M::REVERSED),
            8 => style.add_modifier(M::HIDDEN),
            9 => style.add_modifier(M::CROSSED_OUT),
            22 => style.remove_modifier(M::BOLD | M::DIM),
            23 => style.remove_modifier(M::ITALIC),
            24 => style.remove_modifier(M::UNDERLINED),
            27 => style.remove_modifier(M::REVERSED),
            28 => style.remove_modifier(M::HIDDEN),
            29 => style.remove_modifier(M::CROSSED_OUT),
            30..=37 => style.fg(Color::Indexed(code - 30)),
            40..=47 => style.bg(Color::Indexed(code - 40)),
            90..=97 => style.fg(Color::Indexed(code - 90 + 8)),
            100..=107 => style.bg(Color::Indexed(code - 100 + 8)),
            39 => style.fg(Color::Reset),
            49 => style.bg(Color::Reset),
            38 | 48 => {
                let c = match iter.next()?? {
                    2 => Color::Rgb(iter.next()??, iter.next()??, iter.next()??),
                    5 => Color::Indexed(iter.next()??),
                    _ => return None,
                };
                if code == 38 { style.fg(c) } else { style.bg(c) }
            }
            _ => return None,
        }
    }
    Some(style)
}

#[test]
fn physical_rows_only() {
    let p = parse("\x1b[38;2;100;30;4;3m猫x\nb\x1b[0m!\n", (3, 2)).unwrap();
    assert_eq!(p.plain_rows(), ["猫x", "b!"]);
    assert!(p.styled_rows().unwrap()[1].contains(";38;2;100;30;4;3m"));
    for bad in [
        "\x1b]52;c;x\x07",
        "\x1b[2J",
        "\x1b[38;2;7m",
        "\x1b[3m\u{202e}",
        "abc猫",
        "x\ry",
        "\x1b[?1049h",
        "1\n2",
    ] {
        assert!(parse(bad, (4, 1)).is_err(), "{bad:?}");
    }
}

/// Keep a frozen viewport through resize. Clip rows around a zero-based
/// anchor without reflowing or splitting a glyph. Scene handles horizontal clipping.
pub fn clip_to_anchor(panel: &Panel, row: u16, height: u16) -> Option<(Panel, u16)> {
    let area = panel.buffer.area;
    let width = usize::from(area.width);
    if height == 0
        || row >= area.height
        || area.x != 0
        || area.y != 0
        || width == 0
        || width * usize::from(area.height) != panel.buffer.content.len()
        || panel.buffer.content.len() > MAX_SURFACE_CELLS
    {
        return None;
    }
    let first = (row + 1).saturating_sub(height);
    let count = height.min(area.height - first);
    let start = usize::from(first) * width;
    let end = start + usize::from(count) * width;
    let buffer = ratatui_core::buffer::Buffer {
        area: crate::Rect::new(0, 0, area.width, count),
        content: panel.buffer.content[start..end].to_vec(),
    };
    Some((
        Panel {
            buffer,
            left: 0,
            top: 0,
        },
        row - first,
    ))
}

#[test]
fn clipping_follows_the_anchor_without_mutating_the_saved_rows() {
    let source = parse("a\nb\nc\nd\n", (1, 4)).unwrap();
    let (small, y) = clip_to_anchor(&source, 3, 2).unwrap();
    assert_eq!(y, 1);
    assert_eq!(small.plain_rows(), ["c", "d"]);
    assert_eq!(
        clip_to_anchor(&source, 3, 6).unwrap().0.plain_rows(),
        ["a", "b", "c", "d"]
    );
    assert!(clip_to_anchor(&source, 0, 0).is_none());
}
