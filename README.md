# bd-ui

<img align="right" src="assets/repo-mark.svg" alt="bd-ui repository mark: terminal view cells and selection" width="96" height="96">

Build headless terminal interfaces using Ratatui cells, typed actions, independent views and reusable frame buffers. The application owns effects. `bd-terminal` supplies the event loop. No Weft, terminal driver, model or async runtime is required.

[Build & run](#try-it) · [Checks](scripts/check) · [Development checkpoint](HANDOFF.md) · [Baby Dragon](https://github.com/vesper-dynamics/baby-dragon)

Read the [framework guide](docs/framework.md) or run `cargo run --locked --example surface` for a minimal application with incremental output.

Use `Canvas::bar` for a measured fraction and `Canvas::spinner` for a wait with no known end. Pass a `Spinner` to choose its style, or use `Canvas::scanner` for a wider sweep. All follow the caller’s design. Hosts that draw inline can reuse [the same spinner frames](docs/framework.md#activity-and-progress) without a canvas.

`List` owns a filter and ranks up to 512 hits. Use `replace_by_key` when rows change order. Renderers map semantic theme roles into Ratatui cells. The caller supplies input, terminal size and actions. No terminal probe runs here.

## Try it

Use Rust 1.100.1 on Linux. The source checkout requires `bd-search` and `bd-theme` as siblings. The development version is unpublished. For a local application, add this checkout with `cargo add --path ../bd-ui`.

```sh
cargo run --locked --example basic
cargo test --locked --all-features
./scripts/check
```

Read the [working example](examples/basic.rs), [architecture](docs/architecture.md) or [current checkpoint](HANDOFF.md). Run `cargo doc --locked --no-deps --all-features` for the public API.

## Public areas

| Area | Contents |
| --- | --- |
| `command` | Typed commands, availability and single-chord shortcuts |
| `model` | Selection, focus, trees, virtual rows, streams and drafts |
| `render` | `Canvas`, `Panel`, `Surface`, `Scene`, `snapshot` and the optional `raster` |
| `layout` | Geometry, frames, splits, panes and viewports |
| `input` | Focus routing, pointer capture and key sequences |
| `components` | Lists, tables, fields, menus, text views, charts and activity cues |
| `tasks` | Deadlines and newest-result slots |
| `appearance` | Roles, designs and theme resolution from `bd-theme` |
| `ui` | Ratatui modules for custom drawing |

Every item is also available from the crate root. `command` and `model` build without the default `terminal` feature.

## Contract

Keep action identity separate from display text. Invalid filters disable activation. A paste cannot submit a command. Clip at complete graphemes and preserve selection in monochrome.

## Application views

Use `Table<T>` for a refreshed snapshot. Implement `Row` with a focus key and searchable field. `replace` restores the matching key, `sort_by` changes tie order, and `visible` returns the window around selection. Search uses the same bd-search grammar as Weft history. Keep the source bounded in the host. Errors disable selection until the query is repaired.

`Canvas::new(cols, rows, design)` takes a theme or resolved design and accepts positive u16 dimensions within 262,144 cells. Invalid or oversized requests fall back to a bounded 360 × 120 viewport. Use `Canvas::try_new` to require exact dimensions. Draw clipped text, a scrolling input, relative bars and highlighted fields, then pass `finish().styled_rows()?` to the host. The [frame example](examples/frame.rs) draws a chart into a bordered region. Use `plain_rows()` for snapshots or a plain-text preview.

## Compose a view

Split a canvas's `area()` with `Layout::vertical` or `horizontal` and use `Constraint` for lengths, ratios, minimums, maximums and flexible space. `Frame` returns the remaining inner rectangle after strokes and padding. `region` draws in local coordinates, including centered overlays. `Split` and `Viewport` handle resizing and lazy row ranges.

`Field` performs atomic grapheme edits, selections and optional masking. `Choice` skips disabled controls. `Focus` traps traversal in modal scopes. `Tree` hides collapsed descendants. Bind shortcuts through `command::Registry`, or `KeySequences` for multi-key input. The host still owns submission, clipboard permissions, persistence and timers. Keep large lists in your application and pass just the visible data to `Canvas::rows`. For cooperative fuzzy ranking use `Scan` and discard stale results on a query change.

Use `widget` or `stateful` with the re-exported Ratatui `widgets`, `symbols` and `traits` modules for tables, gauges, charts, scrollbars and custom controls. `Canvas::markdown` supports headings, bullets and fenced code. Use `List::render` with `ListOptions` to brand inline pickers, show a form field or an alert. See [the application tests](tests/application.rs).

## Widget & control catalog

| Control | Method / Type | Purpose |
| --- | --- | --- |
| Inline rich spans | `Canvas::spans` | Multi-role text on one row (in-place diffs, rich list rows) |
| Semantic badge | `Canvas::badge` | Compact status/branch/mode tag returning columns consumed |
| Status bar | `Canvas::status_bar` | Full-width header/footer with left and right-aligned text |
| Shortcut hint bar | `Canvas::keybar` | Accented keycaps + muted labels clipped cleanly to width |
| Tabs & breadcrumbs | `Canvas::tabs` | Selectable horizontal strip returning hit-test `Rect`s |
| Modal dialog | `Canvas::dialog` | Centered bordered overlay with title, Markdown body, and footer |
| Scrollbar | `Canvas::scroll_track` | Proportional thumb track for any `Viewport` |
| Searchable table | `Table<T>` + `Row` | Snapshot-backed table with `bd-search` filtering and key preservation |
| Filterable list | `List<T>` | Bounded 512-hit fuzzy picker with typed host actions |
| Editable field | `Field` + `Canvas::field` | Grapheme-safe input with selection, caret tracking, and password masking |
| Tree & choices | `Tree`, `Choice`, `Focus` | Collapsible hierarchies, disabled-aware selection, and modal focus traps |
| Progress & activity | `Canvas::bar`, `spinner`, `scanner` | Measured bars, braille/ASCII spinners, and reduced-motion fallbacks |
| Charts & sparklines | `Canvas::sparkline`, `Canvas::plot`, `Samples` | Compact inline trend lines and multi-series terminal charts |

`Canvas::field` keeps the caret in view on the current line. `FieldKind::Password` masks presentation only. The application still controls the lifetime of the underlying value. Use `Focus` to return to the previous control after a dialog closes. The active field gets keystrokes before global shortcuts.

## Renderer-neutral interaction

Consumers that don't need terminal rendering can use
`bd-ui = { path = "../bd-ui", default-features = false }`. This builds the
standard-library-only command registry, focus/choice/tree models, virtual
row viewport, bounded stream and settings draft. Default features still
provide the original terminal API. Shared command intents are never executed
by a widget; the host checks current authority and availability.
