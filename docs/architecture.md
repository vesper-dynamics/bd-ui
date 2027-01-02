# Terminal UI ownership

List owns a filter and a bounded ranking of up to 512 hits. Use replace_by_key when rows change order. Renderers map semantic theme roles into Ratatui cells. The caller supplies input, terminal size and actions. No terminal probe runs here.

## Areas

`command` and `model` are renderer-neutral and build without the `terminal` feature; `bd-gui` re-exports them. `render`, `layout`, `input`, `components`, `tasks`, `appearance` and `ui` need it. Source files are private to their area, and the crate root re-exports every item. A type paints into a caller's canvas with `paint` and returns a standalone `Panel` from `render`. `tasks` holds passive state; `bd-terminal` owns the event loop, waiting and terminal I/O.

## Invariant

Keep action identity separate from display text. Invalid filters disable activation. A paste cannot submit a command. Clip at complete graphemes and preserve selection in monochrome.

## Change one behavior

Start with [src/lib.rs](../src/lib.rs). Reproduce it in [tests/frames.rs](../tests/frames.rs) before changing the implementation. Run `cargo run --locked --example basic` for a small working example.

Direct sibling dependencies in the manifest — `bd-search`, `bd-theme`. Other packages resolve through Cargo.lock.

## Application views

[Table](../src/components/table.rs) ranks matching indices by cost, preserving host order on ties. A new query returns to the best match. Snapshot replacement follows a key if present. Multiple records with the same key are ambiguous, so choose keys unique within each sample. Reject control characters and inputs over 1024 bytes. [Canvas](../src/render/canvas.rs) measures sanitized text and applies the same semantic styles and SGR encoder as inline panels. It owns no terminal state.

## Current integration

Start at [application tests](../tests/application.rs) for borders, field masking, cursor visibility, focus, virtual rows and charts. The gallery and process browser exercise full screens. Weft still owns inline input and explicitly supplies its picker title.

## Application framework

[The framework guide](framework.md) covers the lifecycle, geometry, visibility, stale results and resource budgets. The surface owns raster and encoding work. `bd_terminal::runner` presents its rows and owns the event loop. The line provider and theme are separate from the document viewport. Search and input never execute actions.

## Display inputs

[Snapshot import](../src/render/snapshot.rs) accepts a bounded grid of physical rows with a restricted SGR vocabulary. It rejects extra rows, overflow, cursor movement, OSC and other controls. The caller must verify the source pane. A frozen image can follow an anchor through vertical clipping. Scene clips its horizontal edges, including wide glyphs. Growing reveals the original cells again. The snapshot cannot predict the terminal's own line reflow.

The optional [raster module](../src/render/raster.rs) converts a Panel and host-supplied outline fonts to opaque RGB8 for native placement over a live terminal. The first face sets the scale. Indexed colors use the standard cube, with a dark default background. Only the active panel needs pixels. The host decides what to do when an unsupported cluster, missing outline, invalid geometry or four-megapixel budget prevents rendering. Text mode remains available for accessibility and terminal-native fonts.
