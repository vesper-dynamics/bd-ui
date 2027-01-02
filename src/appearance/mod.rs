//! Semantic roles, designs and user theme resolution from `bd-theme`.

pub(crate) mod cell_style;

pub use bd_theme::{
    Border, Depth, Design, Ink, Role, State, Theme, UnknownTheme, no_color,
    settings::{resolve_user_theme, resolve_user_theme_from},
};
