//! Headless terminal interface kit for Baby Dragon.
//!
//! Two areas need no renderer and build without the default `terminal` feature:
//! - [`command`]: typed commands, availability and shortcuts.
//! - [`model`]: selection, focus, trees, virtual rows, streams and drafts.
//!
//! The terminal areas draw cells in memory:
//! - `render`: canvases, panels, incremental surfaces, scenes, snapshots and rasters.
//! - `layout`: geometry, frames, splits, panes and viewports.
//! - `input`: focus routing, pointer capture and key sequences.
//! - `components`: lists, tables, fields, menus, text views, charts and activity cues.
//! - `tasks`: deadlines and newest-result slots.
//! - `appearance`: semantic styling inherited from `bd-theme`.
//! - `ui`: Ratatui modules for custom drawing.
//!
//! Every item is available from its area and directly from the crate root. Only the host can
//! enter a screen, consume physical keys, apply a choice or write rendered rows to a terminal.
#![deny(missing_docs)]

pub mod command;
pub mod model;

pub use command::*;
pub use model::*;

#[cfg(feature = "terminal")]
pub mod appearance;
#[cfg(feature = "terminal")]
pub mod components;
#[cfg(feature = "terminal")]
pub mod input;
#[cfg(feature = "terminal")]
pub mod layout;
#[cfg(feature = "terminal")]
pub mod render;
#[cfg(feature = "terminal")]
pub mod tasks;
#[cfg(feature = "terminal")]
pub mod ui;

#[cfg(feature = "terminal")]
pub use {appearance::*, components::*, input::*, layout::*, render::*, tasks::*, ui::*};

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
    pub use crate::{
        Arrow, Canvas, Constraint, Design, Direction, Field, FieldKind, Frame, Layout, Panel,
        PointerEvent, Position, Rect, Role, Router, Row, Schedule, Split, State, Surface, Table,
        Target, Theme, Viewport, grid,
    };
}
