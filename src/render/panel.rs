//! Finished cells and grapheme-safe clipping.
use ratatui_core::buffer::Buffer;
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
