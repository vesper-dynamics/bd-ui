# Build a terminal application

Start with [the meter](../examples/surface.rs). Run `cargo run --locked --example surface`. Its first draw prepares three rows. Drawing the same value encodes nothing. Updating the meter changes one row. There is no terminal or async dependency in the example.

## Framework boundaries

`bd-ui` handles terminal layout, focus routing, typed controls, and rendering into Ratatui cells. It uses visual roles from [`bd-theme`](https://github.com/vesper-dynamics/bd-theme). [`bd-terminal`](https://github.com/vesper-dynamics/bd-terminal) owns terminal input and output, raw mode, alternate screens, the event loop, signals, and terminal restoration. The application owns its state and effects.

In [Spool](https://github.com/vesper-dynamics/spool), [the view](https://github.com/vesper-dynamics/spool/blob/main/src/view.rs) uses `Canvas::spans` to render inline changes and `Canvas::keybar` for shortcuts. [The application](https://github.com/vesper-dynamics/spool/blob/main/src/app.rs) owns selection and Git actions. `bd_terminal::runner` delivers input, presents frames and releases the terminal for Git and the editor. The [showcase](https://github.com/vesper-dynamics/bd-showcase) exercises more of the widget catalog.

For a native desktop window, use the [`bd-gui` framework guide](https://github.com/vesper-dynamics/bd-gui/blob/main/docs/foundation.md). Both frontends can call the same domain crates.

## Choosing the smallest interface

| Need | Entry point | What stays with the caller |
| --- | --- | --- |
| Single screen or snapshot | `Canvas::new`, `Canvas::try_new`, `finish`, `plain_rows` | Size and destination |
| Full-screen application | `Surface::draw` inside `bd_terminal::runner::Interactive` | State, effects, timers |
| Reusable buffers in another loop | `Surface::draw` | Event timing, state, presentation |
| One pending background result | `Latest`, `Ticket` | Worker, limits, delivery |
| Windowed data | `Canvas::rows`, `DataGrid` | Record source, keys, comparisons |
| Text editing | `Lines`, `TextView` | Text, edits, history, revision |
| Activity and progress | `Canvas::spinner`, `Canvas::scanner`, `Canvas::bar`, `Spinner` | Timing, cancellation and units |
| Live plots | `Samples`, `Series`, `Plot` | Sampling and units |

Import `bd_ui::prelude::*` for ordinary controls and geometry. The re-exported Ratatui widgets remain usable through `Canvas::widget` and `stateful`. Keep each mutable widget state in the application.

## From input to a frame

1. Implement `bd_terminal::runner::Interactive` and call `runner::run`. In `handle`, turn a key into a state change or effect and return the matching `Flow`. Several changes before the next turn produce one frame.
2. In `render`, call `surface.draw(fit(size), design, |canvas| ...)` and return its `rows`. `fit` bounds an extreme terminal report. The runner calls `render` only when something changed.
3. Return `Flow::Suspend` for Ctrl+Z and `Flow::Handoff` to run Git, an editor or another terminal owner. The runner releases the terminal, then repaints. Cancel drags on `Event::Resume`.
4. Schedule independent sample intervals with `Schedule::every`. Supply monotonic milliseconds, dispatch `due` from `Interactive::update` and bound the next input poll with `Interactive::wait`. A delayed timer fires once and stays in phase. Replace or cancel deadlines when a page goes away.
5. Use `Latest<T>` for a single pending result. Send a `Ticket` to a worker and check cancellation between bounded units. Deliver the response on the application thread. The host still bounds its queues, time and input size. The single-threaded runner cannot be combined with a thread pool.

## Layout and input

Keep physical cells zero-based. The rectangle returned by `frame` excludes borders and padding. Use it directly for clipping and pointer targets. `region` gives an isolated local origin, retains one scratch grid per nesting level and copies the result back. For hot paths prefer absolute rectangles. `blit` copies a cached opaque panel. Use `overlay` to keep the underlying image visible through spaces. Key the cache by content, geometry, interaction state and resolved design.

Use `Layout` constraints for stacks and `grid` for equal tracks. `Panes` stores split ratios. Resolve it after resize, hide leaves or zoom one, then pass the returned pane targets to `Router::layout`. Keep handles for drag hit tests. Cancel capture on focus loss and resize. Later targets win overlaps. Register enabled controls once with unique stable IDs. Push a modal scope before accepting modal input and pop it to restore the previous focus.

`Router::dispatch` lets unhandled keys reach parents. A modal always blocks outer shortcuts. `KeySequences` rejects ambiguous prefixes. Cancel a pending sequence on a mode change or deadline. Deliver a paste as one edit to the active field. Reject invalid pastes and disable activation until repaired. `CommandMenu` ranks the commands of a `command::Registry` while keeping labels separate from effects.

## Documents and large collections

Adapt a snapshot to `Lines` by returning its logical line count and `(absolute_byte_offset, borrowed_line)`, excluding LF. Wrap a source in `Folded` for hidden line ranges with original gutter numbers. Give each pane a separate `TextView`. After an edit, translate selections and top anchors before drawing the next revision. Call `reveal` on caret motion and `scroll` for independent navigation. Supply visible absolute byte spans in `Marks`. The last matching span wins. `hit` uses the exact cell map, including tabs and wide graphemes. Repaint before using it after resize.

An exact wrap boundary can put the LF caret on a continuation row. Scrolling uses logical lines. A single long line can require linear work. Keep decorations bounded to the visible region. `Canvas::markdown` is for short formatted descriptions.

For a bounded searchable snapshot, `Table` keeps a cursor by key. `DataGrid` draws only visible cells with a sticky header. Apply its sort keys in the data source. A nonempty Table query ranks relevance first. Host order resolves ties. Use `Find` for resumable document searches, `Scan` for ranked chunks and `Log` for capped streams.

## Budgets and measurements

`Surface` uses two cell grids plus encoded rows. The default limit is 262,144 cells per grid. Check dimensions before converting to u16. `Canvas::try_new` and `Surface` report a `SurfaceError`. `Canvas::new` preserves the bounded 360 × 120 fallback for invalid or oversized input. Nested layers and strings require additional memory.

`draw` clears and repaints the scene, compares cells and encodes changed rows. `repaint` accepts an explicit range of complete rows in local coordinates. Use a full draw for theme, geometry and overlay changes. The terminal performs a separate comparison before writing. `SurfaceStats::bytes` counts generated SGR rows before terminal framing. See [contract tests](../tests/framework.rs) for reproducible examples.

## Retained modal tools

Keep host selection and keyboard focus in each `Layer<T>`. Dispatch each input exactly once to `Scene::active`. Route pointer hits through `hit` in absolute cells. A miss belongs to the modal and cannot fall through. On cancellation consume the event with one `pop`. Refresh the background independently with `replace(0, ...)`. Supply the current state when replacing a layer. Opaque spaces cover prior cells, transparent spaces expose them.

Paint the entire stack inside `Surface::draw`. Diffing the finished image captures exposed cells after movement or dismissal. Resolve the active cursor against the viewport and supply its shape to the terminal. Reflow anchors after resize. The stack allows 32 modals, four surface budgets in total and one budget per panel. See the nested and ticking tests in [framework.rs](../tests/framework.rs).

## Activity and progress

Use a short phase label so the user can understand the wait without motion or color. For known totals, pair `Canvas::bar` with a count and units. A zero maximum produces an empty bar.

Draw a one-cell cue with `Canvas::spinner(row, Spinner::Arc, tick, "Loading")`. `Spinner::default()` is braille dots. Reduced motion selects a stationary marker and an ASCII design selects ASCII strokes. The available loops are Dots, Dots9, Dots10, Arc, CircleQuarters, GrowVertical, GrowHorizontal and Ascii. Both Grow styles repeat, so use them only for unknown durations. The canvas always honors an explicit `Spinner::Still`. Selected sequences come from [cli-spinners](https://github.com/sindresorhus/cli-spinners/blob/main/spinners.json) under the [MIT license](../LICENSE).

For a wider cue, `Canvas::scanner(track, tick, Role::Accent)` advances one cell per tick and reflects at each end. The role controls the light and a trail of decreasing density shows direction in monochrome. Reduced motion centers one stationary light. Keep a separate label next to the track.

Inline renderers can call `Spinner::frame(tick)` for just the character. The library starts no timer. Delay the first draw for quick work, skip missed frames and stop scheduling ticks when the task completes or loses the row. With `Spinner::Still`, refresh only on meaningful changes such as a new phase or elapsed second.
