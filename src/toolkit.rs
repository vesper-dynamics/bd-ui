//! Themed controls and typed commands. Commands carry intent only.
use crate::{Canvas, Frame, Query, Rect, Role, State, Viewport, center};
/// Reuse one command declaration in shortcuts, menus and help.
pub struct Command<'a, T> {
    /// Typed application message.
    pub action: T,
    /// Display name.
    pub name: &'a str,
    /// Shortcut to display.
    pub shortcut: &'a str,
    /// Disabled commands are visible but never returned by a palette.
    pub enabled: bool,
}
/// Filtered command menu. Recreate after the host changes availability.
pub struct Palette<'a, T> {
    items: Vec<&'a Command<'a, T>>,
    cursor: usize,
}
impl<'a, T> Palette<'a, T> {
    /// Rank by display name with declaration-order ties.
    pub fn new(commands: &'a [Command<'a, T>], filter: &str) -> Result<Self, &'static str> {
        let query = Query::parse(filter)?;
        let mut ranked: Vec<_> = commands
            .iter()
            .filter_map(|c| query.find(c.name).map(|hit| (hit.cost, c)))
            .collect();
        ranked.sort_by_key(|v| v.0);
        let items: Vec<_> = ranked.into_iter().map(|v| v.1).collect();
        let cursor = items.iter().position(|c| c.enabled).unwrap_or(0);
        Ok(Self { items, cursor })
    }
    /// Cycle over available entries only.
    pub fn cycle(&mut self, back: bool) {
        let n = self.items.len();
        for _ in 0..n {
            self.cursor = (self.cursor + if back { n - 1 } else { 1 }) % n;
            if self.items[self.cursor].enabled {
                break;
            }
        }
    }
    /// Inspect the active message. The host decides whether to dispatch.
    pub fn selected(&self) -> Option<&T> {
        self.items
            .get(self.cursor)
            .filter(|c| c.enabled)
            .map(|c| &c.action)
    }
    /// Draw a clipped command menu with a scrolling selection.
    pub fn paint(&self, c: &mut Canvas, a: Rect) {
        let view = Viewport {
            offset: self.cursor.saturating_sub(usize::from(a.height) / 2),
        };
        c.rows(a, view, self.items.len(), |c, i, r| {
            let item = self.items[i];
            let role = State {
                focused: i == self.cursor,
                disabled: !item.enabled,
                ..Default::default()
            }
            .role(Role::Body);
            let marker = if i == self.cursor && item.enabled {
                ">"
            } else {
                " "
            };
            c.label(
                r,
                &format!("{marker} {:8} {}", item.shortcut, item.name),
                role,
            );
        })
    }
}
pub use crate::command_menu::RegistryMenu;

/// Single-cell activity cues. The caller owns timing and stops on completion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spinner {
    /// Rotating braille dots.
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
    /// Button with keyboard and pointer state.
    pub fn button(&mut self, a: Rect, label: &str, state: State) {
        self.label(a, &format!("[ {label} ]"), state.role(Role::Raised))
    }
    /// Exclusive choice indicator.
    pub fn radio(&mut self, a: Rect, label: &str, checked: bool, state: State) {
        self.label(
            a,
            &format!("({}) {label}", if checked { '*' } else { ' ' }),
            state.role(Role::Body),
        )
    }
    /// Slider track and thumb. The host decides when to apply changes.
    pub fn slider(&mut self, a: Rect, value: u64, max: u64, state: State) {
        let a = a.intersection(self.area());
        if a.is_empty() {
            return;
        }
        let n = (u128::from(value.min(max)) * u128::from(a.width - 1) / u128::from(max.max(1)))
            as usize;
        self.label(a, &"-".repeat(a.width.into()), Role::Grid);
        self.text(
            usize::from(a.x) + n,
            a.y.into(),
            1,
            "O",
            state.role(Role::Active),
        );
    }
    /// Busy indicator, stationary when motion is reduced.
    pub fn spinner(&mut self, a: Rect, tick: usize, label: &str) {
        self.spinner_with(a, Spinner::Dots, tick, label)
    }

    /// Draw a chosen activity cue and label. The design can require a
    /// stationary marker or ASCII fallback. An explicit Still stays still.
    pub fn spinner_with(&mut self, a: Rect, spinner: Spinner, tick: usize, label: &str) {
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

    /// Anchored menu below the trigger, flipped above when it fits better.
    pub fn popup(&mut self, anchor: Rect, width: u16, height: u16, title: &str) -> Rect {
        let area = self.area();
        let mut r = center(area, width, height);
        r.x = anchor.x.min(area.right() - r.width);
        r.y = if area.bottom().saturating_sub(anchor.bottom()) >= r.height {
            anchor.bottom()
        } else {
            anchor
                .y
                .saturating_sub(r.height)
                .min(area.bottom() - r.height)
        };
        self.clear(r);
        self.frame(
            r,
            Frame {
                active: true,
                ..Frame::new(title)
            },
        )
    }
}
