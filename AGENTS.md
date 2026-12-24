# Working on bd-ui

Filter typed choices and render terminal cells in memory.

1. Check `git status -sb`, recent commits and [HANDOFF.md](HANDOFF.md). Preserve local work.
2. Start in [src/lib.rs](src/lib.rs) and [tests/frames.rs](tests/frames.rs). Read [ownership](docs/architecture.md) when the change touches another subsystem. Keep requests narrow and examples synthetic.
3. Keep action identity separate from display text. Invalid filters disable activation. A paste cannot submit a command. Clip at complete graphemes and preserve selection in monochrome.
4. Keep modules focused. Use a `//!` ownership header, Rustdoc for public APIs, blank lines between decisions and comments explaining constraints or unusual behavior. Format with Rustfmt.
5. Run `./scripts/check`. Check callers for changed behavior and document any missed coverage. Never collect credentials, personal logs or session material as test data.
6. Review the staged diff. Include `Agent:` and `Requested-by:` trailers on each commit. Keep commits local unless publishing is explicitly requested.

Next design question — Benchmark rendering and filtering with large bounded snapshots. Check resizing, keyboard-only selection and accessibility across a second consumer.
