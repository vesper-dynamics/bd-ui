# Working on bd-ui

Filter typed choices and render terminal cells in memory.

Follow the [shared rules](../baby-dragon/AGENTS.md). [HANDOFF.md](HANDOFF.md) says what is true now.

**Start in** [src/lib.rs](src/lib.rs) and [tests/frames.rs](tests/frames.rs); [ownership](docs/architecture.md).

**Rules here**

- Keep action identity separate from display text. Invalid filters disable activation.
- A paste cannot submit a command.
- Clip at complete graphemes and preserve selection in monochrome.

**Focused check** `cargo test --locked --test framework`
