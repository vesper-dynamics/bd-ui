//! Renderer-neutral interaction models and optional terminal widgets. Only the host can enter a screen,
//! consume physical keys, apply a choice or write rendered rows to a terminal.
#![deny(missing_docs)]

pub mod command;
mod controls;
pub mod model;

pub use controls::{Bindings, Choice, Focus, Tree};

// The cell renderer. Everything below needs the default `terminal` feature.
#[cfg(feature = "terminal")]
mod canvas;
#[cfg(feature = "terminal")]
pub mod chart;
#[cfg(feature = "terminal")]
mod command_menu;
#[cfg(feature = "terminal")]
mod components;
#[cfg(feature = "terminal")]
pub mod data;
#[cfg(feature = "terminal")]
pub mod document;
#[cfg(feature = "terminal")]
mod encode;
#[cfg(feature = "terminal")]
mod field;
#[cfg(feature = "terminal")]
pub mod history;
#[cfg(feature = "terminal")]
pub mod interaction;
#[cfg(feature = "terminal")]
mod layout;
#[cfg(feature = "terminal")]
mod list;
#[cfg(feature = "terminal")]
pub mod panes;
#[cfg(feature = "raster")]
pub mod raster;
#[cfg(feature = "terminal")]
mod render;
#[cfg(feature = "terminal")]
pub mod request;
#[cfg(feature = "terminal")]
pub mod scene;
#[cfg(feature = "terminal")]
pub mod schedule;
#[cfg(feature = "terminal")]
pub mod snapshot;
#[cfg(feature = "terminal")]
pub mod surface;
#[cfg(feature = "terminal")]
mod table;
#[cfg(feature = "terminal")]
mod theme;
#[cfg(feature = "terminal")]
pub mod toolkit;
#[cfg(feature = "terminal")]
pub mod views;

#[cfg(feature = "terminal")]
pub use {
    bd_search::{Find, Progress, Query, Scan},
    bd_theme::{
        Border, Depth, Design, Ink, Role, State, Theme, no_color,
        settings::{resolve_user_theme, resolve_user_theme_from},
    },
    canvas::Canvas,
    field::{Field, Kind},
    layout::{Frame, Split, Viewport, center},
    list::{Item, List},
    ratatui_core::{
        layout::{Constraint, Direction, Flex, Layout, Margin, Position, Rect},
        style, symbols, text, widgets as traits,
    },
    ratatui_widgets::{self as widgets, borders::Borders},
    render::{ListOptions, Panel, render},
    table::{Row, Table},
};

/// All user-supplied strings are sanitized before measurement and rendering.
#[cfg(feature = "terminal")]
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .collect()
}

/// Common types for an application or headless preview.
#[cfg(feature = "terminal")]
pub mod prelude {
    pub use crate::interaction::{Arrow, PointEvent, Router, Target, grid};
    pub use crate::schedule::Schedule;
    pub use crate::surface::Surface;
    pub use crate::{
        Canvas, Constraint, Design, Direction, Field, Frame, Kind, Layout, Panel, Position, Rect,
        Role, Row, Split, State, Table, Theme, Viewport,
    };
}
