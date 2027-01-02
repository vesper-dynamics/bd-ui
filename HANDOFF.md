# bd-ui · handoff

## True now

- The public API has nine areas with crate-root exports. See [the README](README.md#public-areas).
- Draws terminal cells in memory: layers, focus, palettes, tables, charts, text
  viewports and spinners. See [the framework guide](docs/framework.md).
- Re-exports `bd-theme` user theme resolution (`resolve_user_theme`, `no_color`)
  for terminal applications.
- Only the top layer receives input; closing it restores focus and cursor.
- `bd_terminal::runner` owns terminal I/O and the event loop. Applications own state,
  timers and effects; Weft keeps its asynchronous prompt loop.
- Without the `terminal` feature only the command registry and interaction models build.

## Broken or untested

- Glyph coverage and perceived motion depend on the terminal font.
- Keyboard-only and crowded use are unchecked across Weft and bd-process.

## Next

- Benchmark rendering and filtering with large bounded snapshots.
