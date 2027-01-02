//! Activity cues for work in progress. The caller owns timing.
use crate::{Canvas, Rect, Role};

/// Single-cell activity cues. The caller owns timing and stops on completion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Spinner {
    /// Rotating braille dots.
    #[default]
    Dots,
    /// A denser braille rotation.
    Dots9,
    /// Two dots tracing a diagonal orbit.
    Dots10,
    /// A rotating segment of a circle.
    Arc,
    /// A circle with a rotating quadrant.
    CircleQuarters,
    /// A block rising and falling from the baseline.
    GrowVertical,
    /// A block expanding and contracting from the left.
    GrowHorizontal,
    /// Four strokes for terminals without braille coverage.
    Ascii,
    /// A stationary marker for reduced motion. No timer required.
    Still,
}

impl Spinner {
    /// Select a frame by tick index, wrapping at the end of the sequence.
    pub fn frame(self, tick: usize) -> char {
        // Selected cli-spinners sequences (MIT, see LICENSE).
        let frames: &[char] = match self {
            Self::Dots => &['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'],
            Self::Dots9 => &['⢹', '⢺', '⢼', '⣸', '⣇', '⡧', '⡗', '⡏'],
            Self::Dots10 => &['⢄', '⢂', '⢁', '⡁', '⡈', '⡐', '⡠'],
            Self::Arc => &['◜', '◠', '◝', '◞', '◡', '◟'],
            Self::CircleQuarters => &['◴', '◷', '◶', '◵'],
            Self::GrowVertical => &['▁', '▃', '▄', '▅', '▆', '▇', '▆', '▅', '▄', '▃'],
            Self::GrowHorizontal => &['▏', '▎', '▍', '▌', '▋', '▊', '▉', '▊', '▋', '▌', '▍', '▎'],
            Self::Ascii => &['|', '/', '-', '\\'],
            Self::Still => &['*'],
        };
        frames[tick % frames.len()]
    }
}

impl Canvas {
    /// Draw a chosen activity cue and label. The design can require a
    /// stationary marker or ASCII fallback. An explicit Still stays still.
    pub fn spinner(&mut self, a: Rect, spinner: Spinner, tick: usize, label: &str) {
        let glyph = if self.design.reduced_motion || spinner == Spinner::Still {
            Spinner::Still
        } else if self.design.ascii {
            Spinner::Ascii
        } else {
            spinner
        }
        .frame(tick);
        self.label(a, &format!("{glyph} {label}"), Role::Info)
    }

    /// Sweep a light across the first row of the visible track, one cell
    /// per tick. Reduced motion parks it in the middle. The caller chooses
    /// the light's color role. The trail also works in monochrome.
    pub fn scanner(&mut self, area: Rect, tick: usize, light: Role) {
        let a = area.intersection(self.area());
        if a.is_empty() {
            return;
        }
        let (x, y, width) = (usize::from(a.x), usize::from(a.y), usize::from(a.width));
        let (rail, glow) = if self.design.ascii {
            ("-", ["#", "=", ":", "."])
        } else {
            ("─", ["█", "▓", "▒", "░"])
        };
        self.label(a, &rail.repeat(width), Role::Grid);
        if width == 1 || self.design.reduced_motion {
            self.text(x + width / 2, y, 1, glow[0], light);
            return;
        }

        // Reflect each recent position separately. On reversal the new
        // head passes back through its own fading trail.
        let end = width - 1;
        let period = 2 * end;
        for age in (0..glow.len().min(width)).rev() {
            let phase = (tick % period + period - age) % period;
            let column = end - phase.abs_diff(end);
            self.text(x + column, y, 1, glow[age], light);
        }
    }
}
