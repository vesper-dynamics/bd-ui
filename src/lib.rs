//! Renderer-neutral interaction models and optional terminal widgets. Only the host can enter a screen,
//! consume physical keys, apply a choice or write rendered rows to a terminal.
#![deny(missing_docs)]
#[cfg(feature = "terminal")]
mod canvas;
pub mod command;
#[cfg(feature = "terminal")]
mod command_menu;
#[cfg(feature = "terminal")]
mod components;
mod controls;
#[cfg(feature = "terminal")]
mod field;
pub mod model;
#[cfg(feature = "terminal")]
pub use bd_search::{Query, Scan};
pub use controls::{Bindings, Choice, Focus, Tree};
#[cfg(feature = "terminal")]
pub use field::{Field, Kind};
#[cfg(feature = "terminal")]
mod layout;
#[cfg(feature = "terminal")]
pub use bd_theme::settings::{resolve_user_theme, resolve_user_theme_from};
#[cfg(feature = "terminal")]
pub use bd_theme::{Border, Depth, Design, Ink, State, no_color};
#[cfg(feature = "terminal")]
pub use layout::{Frame, Split, Viewport, center};
#[cfg(feature = "terminal")]
pub use ratatui_core::layout::{Constraint, Direction, Flex, Layout, Margin, Position, Rect};
#[cfg(feature = "terminal")]
pub use ratatui_core::{style, symbols, text, widgets as traits};
#[cfg(feature = "terminal")]
pub use ratatui_widgets as widgets;
#[cfg(feature = "terminal")]
pub use ratatui_widgets::borders::Borders;

#[cfg(feature = "terminal")]
mod table;
#[cfg(feature = "terminal")]
pub use canvas::Canvas;
#[cfg(feature = "terminal")]
pub use table::{Row, Table};
#[cfg(feature = "terminal")]
pub use theme::Role;
#[cfg(feature = "terminal")]
mod encode;
#[cfg(feature = "terminal")]
pub mod history;
#[cfg(feature = "raster")]
pub mod raster;
#[cfg(feature = "terminal")]
mod render;
#[cfg(feature = "terminal")]
mod theme;
#[cfg(feature = "terminal")]
pub mod viewport;
#[cfg(feature = "terminal")]
use bd_search::Ranked;
#[cfg(feature = "terminal")]
pub use render::{Panel, render, render_named};
#[cfg(feature = "terminal")]
pub use theme::Theme;
#[cfg(feature = "terminal")]
use unicode_segmentation::UnicodeSegmentation;

/// A display row with a typed host action. Only visible text participates in search.
#[cfg(feature = "terminal")]
pub struct Item<T> {
    label: String,
    value: String,
    detail: String,
    action: T,
}

/// All user-supplied strings are sanitized before measurement and rendering.
#[cfg(feature = "terminal")]
fn plain(text: &str) -> String {
    text.chars()
        .filter(|c| !c.is_control() && !matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}'))
        .collect()
}

#[cfg(feature = "terminal")]
impl<T> Item<T> {
    /// Construct a row with a short right-hand value and explanatory preview.
    pub fn new(label: &str, value: &str, detail: &str, action: T) -> Self {
        Self {
            label: plain(label),
            value: plain(value),
            detail: plain(detail),
            action,
        }
    }
    fn text(&self) -> String {
        if self.value.is_empty() {
            self.label.clone()
        } else {
            format!("{}  {}", self.label, self.value)
        }
    }
}

/// Keyboard state for a short list. Load large sources through bounded retrieval first.
#[cfg(feature = "terminal")]
pub struct List<T> {
    title: String,
    items: Vec<Item<T>>,
    query: String,
    matches: Ranked<512>,
    filter: Result<Query, &'static str>,
    cursor: usize,
    rejected: bool,
}

#[cfg(feature = "terminal")]
impl<T> List<T> {
    /// Open with the first item focused and an empty filter.
    pub fn new(title: &str, items: Vec<Item<T>>) -> Self {
        let mut list = Self {
            title: plain(title),
            items,
            query: String::new(),
            matches: Ranked::default(),
            filter: Query::parse(""),
            cursor: 0,
            rejected: false,
        };
        list.refresh();
        list
    }
    /// Focus an existing visible choice, leaving the cursor alone if absent.
    pub fn focus(&mut self, matches: impl Fn(&T) -> bool) {
        if let Some(at) = self
            .matches
            .hits()
            .iter()
            .position(|(i, _)| matches(&self.items[*i].action))
        {
            self.cursor = at;
        }
    }

    /// Rebuild after a value changes. Preserve the selected row when still visible.
    pub fn replace(&mut self, items: Vec<Item<T>>) {
        let previous = self.selected_id();
        self.items = items;
        self.refresh();
        if let Some(position) = self
            .matches
            .hits()
            .iter()
            .position(|(i, _)| Some(*i) == previous)
        {
            self.cursor = position;
        }
    }
    /// Refresh a changing list by domain identity rather than old position.
    /// The key must be unique and stable across snapshots. A missing action
    /// falls back to the first visible match. Invalid filters stay rejected.
    pub fn replace_by_key<K: Eq>(&mut self, items: Vec<Item<T>>, key: impl Fn(&T) -> K) {
        let selected = self.selected().map(&key);
        self.items = items;
        self.refresh();
        if let Some(previous) = selected {
            self.focus(|action| key(action) == previous);
        }
    }

    fn refresh(&mut self) {
        self.cursor = 0;
        self.matches = Ranked::default();
        self.filter = if self.rejected {
            Err("Invalid filter · Ctrl+U clear")
        } else {
            Query::parse(&self.query)
        };
        if let Ok(filter) = &self.filter {
            for (id, item) in self.items.iter().enumerate() {
                if let Some(hit) = filter.find(&item.text()) {
                    self.matches.offer(id, hit);
                }
            }
        }
    }
    /// Append literal filter text, rejecting oversized and control-bearing input.
    pub fn type_text(&mut self, text: &str) {
        if self.query.len() + text.len() <= 256 && plain(text) == text {
            self.query.push_str(text);
        } else {
            self.rejected = true;
        }
        self.refresh();
    }
    /// Disable activation after a host-side paste rejection. A resize must
    /// never reactivate the selection for an outdated query.
    pub fn reject_filter(&mut self) {
        self.rejected = true;
        self.refresh();
    }
    /// Delete one complete grapheme from the filter.
    pub fn backspace(&mut self) {
        if self.rejected {
            self.rejected = false;
            self.refresh();
            return;
        }
        if let Some((i, _)) = self.query.grapheme_indices(true).next_back() {
            self.query.truncate(i);
            self.refresh();
        }
    }
    /// Reset search and return whether there was anything to clear.
    pub fn clear(&mut self) -> bool {
        if self.query.is_empty() && !self.rejected {
            return false;
        }
        self.rejected = false;
        self.query.clear();
        self.refresh();
        true
    }
    /// Move in displayed order. Navigation clamps at either end.
    pub fn move_by(&mut self, delta: isize) {
        self.cursor = self
            .cursor
            .saturating_add_signed(delta)
            .min(self.matches.hits().len().saturating_sub(1))
    }
    fn selected_id(&self) -> Option<usize> {
        self.matches.hits().get(self.cursor).map(|(id, _)| *id)
    }
    /// Borrow the selected action without activating it. Invalid filters select nothing.
    pub fn selected(&self) -> Option<&T> {
        Some(&self.items.get(self.selected_id()?)?.action)
    }
}

#[cfg(feature = "terminal")]
pub mod interaction;
#[cfg(feature = "terminal")]
pub mod schedule;
#[cfg(feature = "terminal")]
pub mod surface;

#[cfg(feature = "terminal")]
pub mod document;
#[cfg(feature = "terminal")]
pub use bd_search::{Find, Progress};

#[cfg(feature = "terminal")]
pub mod chart;
#[cfg(feature = "terminal")]
pub mod data;
#[cfg(feature = "terminal")]
pub mod toolkit;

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

#[cfg(feature = "terminal")]
pub mod application;
#[cfg(feature = "terminal")]
pub mod panes;
#[cfg(feature = "terminal")]
pub mod scene;
#[cfg(feature = "terminal")]
pub mod views;
