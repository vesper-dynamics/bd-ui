//! Lists, tables, fields, menus, text views, charts and activity cues.
//!
//! Most controls are [`Canvas`](crate::Canvas) methods. Types here hold their state or input.

mod activity;
mod chart;
mod command_menu;
mod controls;
mod data_grid;
mod field;
mod filter;
mod history;
mod list;
mod list_view;
mod log;
mod presentation;
mod table;
mod text_view;
mod views;

pub use activity::Spinner;
pub use bd_search::{Find, FindOptions, FindProgress, Query, QueryError, Scan};
pub use chart::{Plot, Samples, Series};
pub use command_menu::CommandMenu;
pub use data_grid::{Column, DataGrid};
pub use field::{Field, FieldKind};
pub use filter::FilterError;
pub use history::{HistoryPicker, HistoryRow};
pub use list::{List, ListItem};
pub use list_view::ListOptions;
pub use log::Log;
pub use table::{Row, Table};
pub use text_view::{FoldError, Folded, Lines, Marks, Span, TextView};
pub use views::Diff;
