# Change history

## 0.5.0-dev · 2026-12-17 · unreleased

Add selectable one-cell spinners and a scanner with a fading trail. Both honor ASCII and reduced motion.

Add reusable surfaces, row damage, application sessions, independent deadlines, focus routing, nested panes, command palettes, virtual grids, charts and text viewports. See [the framework guide](docs/framework.md) and [contract tests](tests/framework.rs).

Add frames, resizable regions, lazy rows, controls, editable fields, themed components, widget adapters and plain snapshots. Inline pickers accept a host title.

## 0.5.0-dev · 2026-12-16 · unreleased

- Added a refreshable ranked table and a clipped cell canvas shared by interactive applications.

Derived from the tracked Weft source at `9ec77472c43c595b4a873b20128f6551098765f3`. Earlier history remains in the original repository.

List owns a filter and a bounded ranking of up to 512 hits. Use replace_by_key when rows change order. Renderers map semantic theme roles into Ratatui cells. The caller supplies input, terminal size and actions. No terminal probe runs here.
