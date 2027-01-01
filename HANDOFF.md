# bd-ui · handoff

## True now

- Draws terminal cells in memory: layers, focus, palettes, tables, charts, text
  viewports and spinners. See [the framework guide](docs/framework.md).
- Re-exports `bd-theme` user theme resolution (`resolve_user_theme`, `no_color`)
  for terminal applications.
- Only the top layer receives input; closing it restores focus and cursor.
- Hosts own terminal I/O, clocks and shell policy.

## Broken or untested

- Glyph coverage and perceived motion depend on the terminal font.
- Keyboard-only and crowded use are unchecked across Weft and bd-process.

## Next

- Benchmark rendering and filtering with large bounded snapshots.
