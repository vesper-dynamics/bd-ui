# Spinner choices · 0.5.0-dev

`Canvas::spinner_with` adds six selectable loops to the existing dots, ASCII and stationary frames. `Canvas::scanner` draws a reflected sweep in the supplied role. The caller chooses the tick and owns any phase label. See [activity and progress](docs/framework.md#activity-and-progress) and [frame credits](LICENSE). Downstream exhaustive matches on `Spinner` need the new variants.

`./scripts/check` passed, including one-cell widths, label placement, reflection, clipping, ASCII and reduced motion. The [gallery](../bd-showcase/src/spinners.rs) exercises all loops together. The PTY checks terminal output. Inspect glyph coverage and perceived motion on the workstation.

# Activity indicators · development

`toolkit::Spinner` supplies the single-cell frames shared by the canvas and Weft’s inline request display. The canvas observes the design’s ASCII and reduced motion flags. Callers own clocks and output. See [activity and progress](docs/framework.md#activity-and-progress).

`./scripts/check` passed, including frame width, rotation, static mode and design selection. Weft’s scripted PTY also exercised a stationary monochrome wait followed by streamed text. Check braille coverage in the actual terminal font.

# bd-ui checkpoint · 2026-12-18

Read [display inputs](docs/architecture.md#display-inputs) for scoped viewport import and optional RGB rendering. The host still owns file reads, protocol choice, keyboard input and terminal output.

`./scripts/check` passed including palette conversion, malformed controls, physical rows, frozen resize clipping, nested focus and damage. Weft exercised real rendered panels through libghostty-vt and a separate local tmux pane. The archive consumer passed with default features. Font metrics and coverage depend on host fonts. Shaped clusters and missing outlines require a text fallback.

## Earlier checkpoint · 2026-12-17

## Implemented locally

Scene retains bounded panels and host state. Surface compares final cells. Nested focus, caret, wide text and damage pass tests/framework.rs and scripts/check. Hosts dispatch to active state and reflow on resize. Repeated tiny-screen and transparent clipping tests refresh the base while the modal owns paste.

## Original acceptance criteria

Add reusable retained composition to the framework. Start in [surface.rs](src/surface.rs), [interaction.rs](src/interaction.rs) and [framework tests](tests/framework.rs). First write a test with a base, a dialog and a nested picker. Close them one at a time and compare visible cells, cursor and focus with each prior state.

- Compose bounded, clipped layers over a retained base. Support transparent regions, opaque blanks, anchored panels and full-screen layers. Preserve wide glyphs, combining text, styles and monochrome selection. Resize or reject over-budget geometry safely.
- Only the top modal receives keys, paste and pointer events. Swallow dismissal once. Restore prior focus, selection and cursor. Allow underlying state to advance on its own deadlines. Reveal the latest state on dismissal.
- Diff the final composition. Moving or closing a layer damages the exposed region too. Verify no output for an identical frame, including stable cursor state. Test tiny screens, clipping through wide cells, repeated open/close, resize and nested cancellation.

Keep terminal I/O in bd-terminal and shell policy in Weft. No independent movable windows. Run `cargo test --locked --test framework`, then `./scripts/check`. Verify both [Weft](../weft/HANDOFF.md) and [the showcase](../bd-showcase/HANDOFF.md) consume the public API.

## Prior checkpoint

Add reusable surfaces, row damage, application sessions, independent deadlines, focus routing, nested panes, command palettes, virtual grids, charts and text viewports. See [the framework guide](docs/framework.md) and [contract tests](tests/framework.rs).

Start at [application tests](tests/application.rs) for borders, field masking, cursor visibility, focus, virtual rows and charts. The gallery and process browser exercise full screens. Weft still owns inline input and explicitly supplies its picker title.

**Development branch.** Filter typed choices and render terminal cells in memory.

Read [src/lib.rs](src/lib.rs) and [tests/frames.rs](tests/frames.rs) for the current contract. Use `./scripts/check` for formatting, type checks, Clippy, tests, Rustdoc and the example. The ecosystem checkpoint tracks the separate archive consumer test.

Read [table.rs](src/table.rs) for persistent focus and [canvas.rs](src/canvas.rs) for drawing. Run `cargo test --locked` and exercise the consumer in bd-process.

**Next investigation.** Benchmark rendering and filtering with large bounded snapshots. Check keyboard accessibility and crowded displays across Weft and bdprocess.
