# bd-ui

Build headless terminal interfaces using Ratatui cells, typed actions, independent views and reusable frame buffers. The application owns effects and the event loop. No Weft, terminal driver, model or async runtime is required.

Read the [framework guide](docs/framework.md) or run `cargo run --locked --example session` for a minimal application with incremental output.

Use `Canvas::bar` for a measured fraction and `Canvas::spinner` for a wait with no known end. Choose a style with `Canvas::spinner_with` or use `Canvas::scanner` for a wider sweep. All four follow the caller’s design. Hosts that draw inline can reuse [the same spinner frames](docs/framework.md#activity-and-progress) without a canvas.

`List` owns a filter and ranks up to 512 hits. Use `replace_by_key` when rows change order. Renderers map semantic theme roles into Ratatui cells. The caller supplies input, terminal size and actions. No terminal probe runs here.

## Try it

Use Rust 1.100.1 on Linux. The source checkout requires `bd-search` and `bd-theme` as siblings. The development version is unpublished. For a local application, add this checkout with `cargo add --path ../bd-ui`.

```sh
cargo run --locked --example basic
cargo test --locked --all-features
./scripts/check
```

Read the [working example](examples/basic.rs), [architecture](docs/architecture.md) or [current checkpoint](HANDOFF.md). Run `cargo doc --locked --no-deps --all-features` for the public API.

## Contract

Keep action identity separate from display text. Invalid filters disable activation. A paste cannot submit a command. Clip at complete graphemes and preserve selection in monochrome.

## Application views

Use `Table<T>` for a refreshed snapshot. Implement `Row` with a focus key and searchable field. `replace` restores the matching key, `sort_by` changes tie order, and `visible` returns the window around selection. Search uses the same bd-search grammar as Weft history. Keep the source bounded in the host. Errors disable selection until the query is repaired.

`Canvas::new(cols, rows, theme)` accepts positive u16 dimensions within 262,144 cells. Invalid or oversized requests fall back to a bounded 360 × 120 viewport. Use `Canvas::try_sized` to require exact dimensions. Draw clipped text, a scrolling input, relative bars and highlighted fields, then pass `finish().styled_rows()?` to the host. The [frame example](examples/frame.rs) draws a chart into a bordered region. Use `plain_rows()` for snapshots or a plain-text preview.

## Compose a view

Use `Canvas::styled` with a resolved design. Split its `area()` with `Layout::vertical` or `horizontal` and use `Constraint` for lengths, ratios, minimums, maximums and flexible space. `Frame` returns the remaining inner rectangle after strokes and padding. `region` draws in local coordinates, including centered overlays. `Split` and `Viewport` handle resizing and lazy row ranges.

`Field` performs atomic grapheme edits, selections and optional masking. `Choice` skips disabled controls. `Focus` traps traversal in modal scopes. `Tree` hides collapsed descendants. Bind application messages through `Bindings`. The host still owns submission, clipboard permissions, persistence and timers. Keep large lists in your application and pass just the visible data to `Canvas::rows`. For cooperative fuzzy ranking use `Scan` and discard stale results on a query change.

Use `widget` or `stateful` with the re-exported Ratatui `widgets`, `symbols` and `traits` modules for tables, gauges, charts, scrollbars and custom controls. `document` supports headings, bullets and fenced code. Use `render_named` to brand inline pickers. See [the application tests](tests/application.rs).

`Canvas::field` keeps the caret in view on the current line. `Kind::Password` masks presentation only. The application still controls the lifetime of the underlying value. Use `Focus` to return to the previous control after a dialog closes. The active field gets keystrokes before global shortcuts.
