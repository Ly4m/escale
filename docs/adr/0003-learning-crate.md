# Learning content and logic in their own crate

The Notes module needs lessons, a quiz and saved progress. All of it is pure logic and data: TOML content with placeholders expanded by `theory`, the quiz state machine, how the instrument shown and the answer method are linked, and the progress file format. We put it in a new crate, `crates/learning`, which depends on `theory`, `serde` and `toml` and builds and tests on any OS. `crates/app` depends on `learning` and only does the GUI, timers, audio and file I/O.

## Considered Options

- **In `theory`**: rejected. `theory` must stay dependency-free, so it cannot take `serde` or `toml`, and lessons and a quiz are teaching, not music theory.
- **In `app`**: rejected. The app builds GPUI, so its tests only run on macOS; agents in the Linux sandbox could not check the content, the quiz or the progress format.
- **A new crate `learning`**: chosen.

## Consequences

- `theory` stays free of dependencies; it only gains `FromStr` for notes and pitch classes, which the content uses.
- Broken content fails `cargo test -p learning`, so the app can load it with `expect`.
- The check list in `JETFACTORY.md` gains "Learning tests" and "Learning lint", both runnable on any OS.
