//! Reusable frame storage and row damage. The terminal still owns physical presentation.
use crate::{Canvas, Design, Rect, Role, encode};
use ratatui_core::buffer::{Buffer, Cell};

/// Default per-buffer cell budget, independent of aspect ratio.
pub const CELLS: usize = 262_144;

/// Bound a reported terminal size to one default surface. Ordinary sizes are
/// unchanged. Larger ones show a 360 × 120 viewport at the top left.
pub fn fit((width, height): (usize, usize)) -> (usize, usize) {
    if width.saturating_mul(height) > CELLS {
        (width.min(360), height.min(120))
    } else {
        (width, height)
    }
}

/// Why a surface could not be allocated or drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SurfaceError {
    /// A dimension is zero, exceeds u16 or exceeds the cell budget.
    Size,
    /// The cell grid could not be allocated.
    Allocation,
    /// A partial repaint came before the first complete draw.
    NotDrawn,
    /// The repaint range is empty or outside the surface.
    Range,
    /// A row could not be encoded.
    Encoding,
}
impl std::fmt::Display for SurfaceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Size => "invalid dimensions or surface budget exceeded",
            Self::Allocation => "surface allocation failed",
            Self::NotDrawn => "draw the initial scene first",
            Self::Range => "invalid damage range",
            Self::Encoding => "encoding failed",
        })
    }
}
impl std::error::Error for SurfaceError {}
impl From<SurfaceError> for std::io::Error {
    fn from(error: SurfaceError) -> Self {
        Self::other(error)
    }
}

impl Canvas {
    /// Exact geometry, including wide and tall screens. Reject zero, over-u16
    /// and over-[`CELLS`] sizes before allocation.
    pub fn try_new(
        width: usize,
        height: usize,
        design: impl Into<Design>,
    ) -> Result<Self, SurfaceError> {
        Self::within(width, height, design.into(), CELLS)
    }
    pub(crate) fn within(
        w: usize,
        h: usize,
        design: Design,
        budget: usize,
    ) -> Result<Self, SurfaceError> {
        if w == 0
            || h == 0
            || w > u16::MAX as usize
            || h > u16::MAX as usize
            || w.checked_mul(h).is_none_or(|n| n > budget)
        {
            return Err(SurfaceError::Size);
        }
        let mut content = Vec::new();
        content
            .try_reserve_exact(w * h)
            .map_err(|_| SurfaceError::Allocation)?;
        content.resize(w * h, Cell::default());
        let area = Rect::new(0, 0, w as u16, h as u16);
        let mut result = Self {
            buffer: Buffer { area, content },
            scratch: None,
            design,
        };
        result.buffer.set_style(area, result.style(Role::Body));
        Ok(result)
    }
    /// Erase stale glyphs and modifiers before repainting a layer.
    pub fn clear(&mut self, area: Rect) {
        let area = self.area().intersection(area);
        let base = self.style(Role::Body);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut self.buffer[(x, y)];
                cell.reset();
                cell.set_style(base);
            }
        }
    }
    /// Draw an opaque cached panel at a cell origin. Clips the source to the target.
    pub fn blit(&mut self, at: Rect, panel: &crate::Panel) {
        let area = at.intersection(self.area());
        let src = &panel.buffer;
        let w = area.width.min(src.area.width);
        for y in 0..area.height.min(src.area.height) {
            // An opaque edge may bisect a glyph already on the canvas.
            if w > 0
                && area.x > 0
                && unicode_width::UnicodeWidthStr::width(
                    self.buffer[(area.x - 1, area.y + y)].symbol(),
                ) > 1
            {
                self.buffer[(area.x - 1, area.y + y)].reset();
            }
            for x in 0..w {
                let cell = &src[(src.area.x + x, src.area.y + y)];
                let dest = &mut self.buffer[(area.x + x, area.y + y)];
                if x + 1 == w && unicode_width::UnicodeWidthStr::width(cell.symbol()) > 1 {
                    dest.reset()
                } else {
                    dest.clone_from(cell)
                }
            }
        }
    }
}

/// Work actually performed on a frame.
#[derive(Clone, Copy, Default, Debug)]
pub struct Stats {
    /// Rows compared.
    pub compared: usize,
    /// Rows encoded.
    pub encoded: usize,
    /// Number of styled bytes regenerated, before terminal framing.
    pub bytes: usize,
}
/// Borrowed presentation. Unchanged rows remain available for terminal recovery.
pub struct Output<'a> {
    /// Complete styled image.
    pub rows: &'a [String],
    /// Work for this draw.
    pub stats: Stats,
}
/// Double-buffered application surface. Retains two cell grids and the latest encoded image.
pub struct Surface {
    budget: usize,
    current: Option<Canvas>,
    previous: Option<Canvas>,
    rows: Vec<String>,
}
impl Default for Surface {
    fn default() -> Self {
        Self::new(CELLS)
    }
}
impl Surface {
    /// Set the maximum cells in each grid.
    pub fn new(budget: usize) -> Self {
        Self {
            budget,
            current: None,
            previous: None,
            rows: vec![],
        }
    }
    /// Redraw the entire scene and encode only changed rows.
    pub fn draw(
        &mut self,
        size: (usize, usize),
        design: Design,
        paint: impl FnOnce(&mut Canvas),
    ) -> Result<Output<'_>, SurfaceError> {
        if self.current.as_ref().is_none_or(|c| c.size() != size) {
            let a = Canvas::within(size.0, size.1, design.clone(), self.budget)?;
            let b = Canvas::within(size.0, size.1, design.clone(), self.budget)?;
            self.current = Some(a);
            self.previous = Some(b);
            self.rows.clear();
        }
        let canvas = self.current.as_mut().ok_or(SurfaceError::NotDrawn)?;
        canvas.design = design;
        canvas.clear(canvas.area());
        paint(canvas);
        self.finish(0..size.1)
    }
    /// Repaint complete rows of an existing scene. The closure receives just those rows
    /// in local coordinates. Use draw after resize, layout changes or theme changes.
    pub fn repaint(
        &mut self,
        range: std::ops::Range<usize>,
        paint: impl FnOnce(&mut Canvas),
    ) -> Result<Output<'_>, SurfaceError> {
        let c = self.current.as_mut().ok_or(SurfaceError::NotDrawn)?;
        if range.start >= range.end || range.end > c.size().1 {
            return Err(SurfaceError::Range);
        }
        c.region(
            Rect::new(0, range.start as u16, c.area().width, range.len() as u16),
            paint,
        );
        self.finish(range)
    }
    fn finish(&mut self, range: std::ops::Range<usize>) -> Result<Output<'_>, SurfaceError> {
        let c = self.current.as_ref().ok_or(SurfaceError::NotDrawn)?;
        let prev = self.previous.as_mut().ok_or(SurfaceError::NotDrawn)?;
        let (w, h) = c.size();
        let first = self.rows.len() != h;
        self.rows.resize_with(h, String::new);
        let mut stats = Stats {
            compared: range.len(),
            ..Stats::default()
        };
        for y in range {
            let row = y * w..(y + 1) * w;
            let cells = &c.buffer.content[row.clone()];
            let old = &mut prev.buffer.content[row];
            if first || cells != old {
                self.rows[y] =
                    encode::encode(&c.buffer, y as u16).map_err(|_| SurfaceError::Encoding)?;
                old.clone_from_slice(cells);
                stats.encoded += 1;
                stats.bytes += self.rows[y].len();
            }
        }
        Ok(Output {
            rows: &self.rows,
            stats,
        })
    }
}

impl Canvas {
    /// Copy glyphs, leaving cells under spaces visible. A clipped wide glyph
    /// is skipped as a unit. Never leave half of a previous wide glyph visible.
    pub fn overlay(&mut self, at: Rect, panel: &crate::Panel) {
        use unicode_width::UnicodeWidthStr;
        let area = at.intersection(self.area());
        let src = &panel.buffer;
        let w = area.width.min(src.area.width);
        for y in 0..area.height.min(src.area.height) {
            let mut x = 0;
            while x < w {
                let cell = &src[(src.area.x + x, src.area.y + y)];
                let width = cell.symbol().width().clamp(1, 2) as u16;
                if width > w - x {
                    break;
                }
                if cell.symbol() != " " {
                    let (col, row) = (area.x + x, area.y + y);
                    if col > 0 && self.buffer[(col - 1, row)].symbol().width() > 1 {
                        self.buffer[(col - 1, row)].reset();
                    }
                    for n in 0..width {
                        self.buffer[(col + n, row)]
                            .clone_from(&src[(src.area.x + x + n, src.area.y + y)]);
                    }
                }
                x += width;
            }
        }
    }
}
