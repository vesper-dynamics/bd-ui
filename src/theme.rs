//! Indexed colors work without terminal probing. Selection has a text marker
//! even in monochrome, where color conveys no information.
pub use bd_theme::Theme;
use ratatui_core::style::{Color, Modifier, Style};

pub(crate) struct Palette {
    pub base: Style,
    pub accent: Style,
    pub muted: Style,
    pub selected: Style,
    pub highlight: Style,
    pub alert: Style,
}

pub(crate) trait RenderTheme {
    fn palette(self) -> Palette;
}

pub use bd_theme::Role;

fn color(ink: bd_theme::Ink) -> Color {
    match ink {
        bd_theme::Ink::Rgb(r, g, b) => Color::Rgb(r, g, b),
        bd_theme::Ink::Index(n) => Color::Indexed(n),
        bd_theme::Ink::Default => Color::Reset,
    }
}

pub(crate) fn style(design: &crate::Design, role: Role) -> Style {
    let paint = design.style(role);
    let mut style = Style::default().fg(color(paint.fg)).bg(color(paint.bg));
    for (enabled, flag) in [
        (paint.bold, Modifier::BOLD),
        (paint.underline, Modifier::UNDERLINED),
        (paint.reverse, Modifier::REVERSED),
    ] {
        if enabled {
            style = style.add_modifier(flag);
        }
    }
    style
}

impl RenderTheme for Theme {
    fn palette(self) -> Palette {
        let design = crate::Design::from(self);
        Palette {
            base: style(&design, Role::Body),
            accent: style(&design, Role::Accent),
            muted: style(&design, Role::Muted),
            selected: style(&design, Role::Focus),
            highlight: Style {
                bg: None,
                ..style(&design, Role::Match)
            },
            alert: style(&design, Role::Alert),
        }
    }
}
