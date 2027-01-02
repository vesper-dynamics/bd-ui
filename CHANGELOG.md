# Change history

## 0.8.0 · Unreleased

Re-exports bd-theme 0.6, where parsing a `Theme` returns `UnknownTheme` instead of text. No name in this package changed, and neither did rendering.

## 0.7.0 · Unreleased

Follows the bd-search 0.6 names. Rendering and behavior are unchanged. There are no compatibility aliases.

| 0.6 | 0.7 |
| --- | --- |
| `Progress` | `FindProgress` |
| `Find::literal(revision, len, start, needle)` | `Find::literal(revision, len, start, needle, FindOptions::default())` |
| `FilterError::Invalid(&'static str)` | `FilterError::Invalid(QueryError)` |

## 0.6.0 · Unreleased

One public area and one name for each item, all re-exported from the crate root. Rendering and behavior are unchanged. There are no compatibility aliases.

| 0.5 | 0.6 |
| --- | --- |
| Modules `chart`, `data`, `document`, `history`, `interaction`, `panes`, `request`, `scene`, `schedule`, `surface`, `toolkit`, `views` | The crate root, or `components`, `input`, `layout`, `render` or `tasks` |
| `chart::History` | `Samples` |
| `history::Row`, `history::capacity`, `history::render(…)` | `HistoryRow`, `HistoryPicker::capacity`, `HistoryPicker { … }.render(size, theme)` |
| `render(&list, size, theme, options)` | `list.render(size, theme, options)` |
| `Kind`, `Item`, `data::Grid` | `FieldKind`, `ListItem`, `DataGrid` |
| `PointEvent`, `panes::Plan` | `PointerEvent`, `PanePlan` |
| `Chords`, `Stroke` | `KeySequences`, `SequenceMatch` |
| `surface::CELLS`, `Output`, `Stats` | `MAX_SURFACE_CELLS`, `SurfaceOutput`, `SurfaceStats` |
| `Canvas::spinner(area, tick, label)`, `Canvas::spinner_with` | `Canvas::spinner(area, spinner, tick, label)` |
| `Canvas::document` | `Canvas::markdown` |
| `Fonts::paint` | `Fonts::rasterize` |
| `Bindings` | `command::Registry` |
| Fallible `new` on `Registry`, `Scene`, `Folded`, `CommandMenu` | `try_new` |
| `Target::inside`, `Layer::caret`, `Panes::split` | `with_parent`, `with_cursor`, `with_split` |
| `Draft::dirty` | `is_dirty` |
| `Router::open`, `Router::close` | `push`, `pop` |
| `&'static str` errors | `FilterError`, `SequenceError`, `FoldError` |
| `snapshot::parse` and `Fonts::paint` returning `Option`, `Fonts::add` returning `bool` | `Result` with `SnapshotError` or `RasterError` |

`RegistryError` implements `Display` and `Error`.

## 0.5.0 · 2027-01-02 · unreleased

Renamed: `Canvas::styled` to `Canvas::new`, which takes a theme or design, `Canvas::try_sized` to `try_new`, `List::type_text` to `insert`, `toolkit::RegistryMenu` to `CommandMenu`, module `viewport` to `snapshot` with `parse` and `clip_to_anchor`, module `application` to `request`, `Ticket::cancelled` to `is_cancelled`. `render` takes `ListOptions` and replaces `render_named`.

Surfaces and scenes return `SurfaceError` and `SceneError`. Add `surface::fit`.

Removed `Application` and `Session` in favor of `bd_terminal::runner`, and `toolkit::Palette` and `toolkit::Command` in favor of `CommandMenu` over `command::Registry`.

## 0.5.0-dev · 2026-12-17 · unreleased

Add selectable one-cell spinners and a scanner with a fading trail. Both honor ASCII and reduced motion.

Add reusable surfaces, row damage, application sessions, independent deadlines, focus routing, nested panes, command palettes, virtual grids, charts and text viewports. See [the framework guide](docs/framework.md) and [contract tests](tests/framework.rs).

Add frames, resizable regions, lazy rows, controls, editable fields, themed components, widget adapters and plain snapshots. Inline pickers accept a host title.

## 0.5.0-dev · 2026-12-16 · unreleased

- Added a refreshable ranked table and a clipped cell canvas shared by interactive applications.

Derived from the tracked Weft source at `9ec77472c43c595b4a873b20128f6551098765f3`. Earlier history remains in the original repository.

List owns a filter and a bounded ranking of up to 512 hits. Use replace_by_key when rows change order. Renderers map semantic theme roles into Ratatui cells. The caller supplies input, terminal size and actions. No terminal probe runs here.
