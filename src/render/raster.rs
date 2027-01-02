//! Rasterize an opaque panel without reading files, capturing the screen or doing terminal I/O.
use crate::Panel;
use ab_glyph::{Font, FontArc, ScaleFont, point};
use ratatui_core::style::{Color, Modifier};
use unicode_width::UnicodeWidthStr;

/// Why a font was rejected or a panel needs its text fallback.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterError {
    /// The bytes are not a supported outline font.
    InvalidFont,
    /// The panel or cell size is invalid, or exceeds the pixel budget.
    Geometry,
    /// No supplied face can draw one of the clusters.
    MissingGlyph,
}
impl std::fmt::Display for RasterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::InvalidFont => "invalid font",
            Self::Geometry => "invalid raster geometry or pixel budget exceeded",
            Self::MissingGlyph => "no font can draw this text",
        })
    }
}
impl std::error::Error for RasterError {}

/// Ordered outline faces supplied by the application. The first face sets the cell advance.
#[derive(Default)]
pub struct Fonts(Vec<FontArc>);

impl Fonts {
    /// Add an in-memory TrueType or OpenType face. An invalid font changes nothing.
    pub fn add(&mut self, bytes: Vec<u8>) -> Result<(), RasterError> {
        let font = FontArc::try_from_vec(bytes).map_err(|_| RasterError::InvalidFont)?;
        self.0.push(font);
        Ok(())
    }

    /// Produce packed RGB8 data, top row first. Fall back to text on missing
    /// outlines, complex clusters, invalid cell sizes or images over 4 Mpixels.
    pub fn rasterize(&self, panel: &Panel, cell: (usize, usize)) -> Result<Vec<u8>, RasterError> {
        let (cw, ch) = cell;
        let area = panel.buffer.area;
        if !(3..=64).contains(&cw)
            || !(6..=128).contains(&ch)
            || area.x != 0
            || area.y != 0
            || area.is_empty()
            || panel.buffer.content.len() != area.area() as usize
        {
            return Err(RasterError::Geometry);
        }
        let width = cw * usize::from(area.width);
        let height = ch * usize::from(area.height);
        let count = width.checked_mul(height).ok_or(RasterError::Geometry)?;
        if count > 4 * 1024 * 1024 {
            return Err(RasterError::Geometry);
        }

        let primary = self
            .0
            .first()
            .ok_or(RasterError::MissingGlyph)?
            .as_scaled(ch as f32);
        let scale = (cw as f32 / primary.h_advance(primary.glyph_id('M'))).min(1.0) * ch as f32;
        let mut pixels = vec![0; count * 3];
        for row in 0..area.height {
            let mut col = 0;
            while col < area.width {
                let c = &panel.buffer[(col, row)];
                let text = c.symbol();
                let cells = text.width().clamp(1, 2);
                if cells > usize::from(area.width - col) {
                    return Err(RasterError::Geometry);
                }
                let w = cells * cw;
                let start = (usize::from(row) * ch * width + usize::from(col) * cw) * 3;
                let mut fg = rgb(c.fg, [224, 224, 224]);
                let mut bg = rgb(c.bg, [30, 30, 30]);
                if c.modifier.contains(Modifier::REVERSED) {
                    std::mem::swap(&mut fg, &mut bg);
                }
                for y in 0..ch {
                    let pos = start + y * width * 3;
                    let underline = c.modifier.contains(Modifier::UNDERLINED) && y == ch - 2;
                    for px in pixels[pos..pos + w * 3].as_chunks_mut::<3>().0 {
                        px.copy_from_slice(if underline { &fg } else { &bg });
                    }
                }
                if text != " " && !c.modifier.contains(Modifier::HIDDEN) {
                    let mut chars = text.chars();
                    let symbol = chars.next().ok_or(RasterError::MissingGlyph)?;
                    if chars.next().is_some() || symbol.is_control() {
                        return Err(RasterError::MissingGlyph);
                    }
                    let glyph = self
                        .0
                        .iter()
                        .find_map(|font| {
                            let id = font.glyph_id(symbol);
                            if id.0 == 0 {
                                return None;
                            }
                            let scaled = font.as_scaled(scale);
                            let left = (w as f32 - scaled.h_advance(id)) / 2.0;
                            let baseline = (ch as f32 - scale) / 2.0 + scaled.ascent();
                            font.outline_glyph(
                                id.with_scale_and_position(scale, point(left, baseline.round())),
                            )
                        })
                        .ok_or(RasterError::MissingGlyph)?;
                    let origin = glyph.px_bounds().min;
                    glyph.draw(|x, y, coverage| {
                        let x = origin.x as i32 + x as i32;
                        let y = origin.y as i32 + y as i32;
                        if x < 0 || y < 0 || x >= w as i32 || y >= ch as i32 {
                            return;
                        }
                        let pos = start + (y as usize * width + x as usize) * 3;
                        for i in 0..3 {
                            let a = if c.modifier.contains(Modifier::BOLD) {
                                coverage.sqrt()
                            } else {
                                coverage
                            };
                            pixels[pos + i] =
                                (fg[i] as f32 * a + bg[i] as f32 * (1.0 - a)).round() as u8;
                        }
                    });
                }
                col += cells as u16;
            }
        }
        Ok(pixels)
    }
}

fn rgb(c: Color, default: [u8; 3]) -> [u8; 3] {
    match c {
        Color::Rgb(r, g, b) => [r, g, b],
        Color::Indexed(n @ 232..) => [8 + (n - 232) * 10; 3],
        Color::Indexed(n @ 16..) => {
            let level = |i: u8| [0, 95, 135, 175, 215, 255][usize::from(i % 6)];
            let k = n - 16;
            [level(k / 36), level(k / 6), level(k)]
        }
        Color::Reset => default,
        named => {
            let n = match named {
                Color::Indexed(index) => index,
                _ => {
                    let v = crate::render::encode::ansi(named);
                    if v >= 60 { v - 52 } else { v }
                }
            };
            match n {
                0 => [0; 3],
                7 => [192; 3],
                8 => [128; 3],
                _ => [1, 2, 4].map(|bit| {
                    if n & bit == 0 {
                        0
                    } else if n < 8 {
                        128
                    } else {
                        255
                    }
                }),
            }
        }
    }
}

#[test]
fn palette_and_geometry_are_bounded() {
    assert_eq!(rgb(Color::Indexed(183), [0; 3]), [215, 175, 255]);
    assert_eq!(rgb(Color::Indexed(60), [0; 3]), [95, 95, 135]);
    assert_eq!(rgb(Color::LightBlue, [0; 3]), [0, 0, 255]);
    let mut fonts = Fonts::default();
    assert_eq!(fonts.add(vec![1, 2, 3]), Err(RasterError::InvalidFont));
    let panel = crate::Canvas::new(2, 1, crate::Theme::Mono).finish();
    assert!(fonts.rasterize(&panel, (9, 19)).is_err());
    assert!(fonts.rasterize(&panel, (usize::MAX, 1)).is_err());
}
