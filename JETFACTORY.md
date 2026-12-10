# JetFactory guide

## Scope

- Cargo workspace (Rust, edition 2024), four crates:
  - `crates/theory`: pure music theory library, no dependencies, builds on any OS.
  - `crates/synth`: the hand-written polyphonic synth (voices, envelope, filter, echo, fill function); depends only on `theory`, builds on any OS.
  - `crates/learning`: the Notes module's content (TOML lessons and gear tasks), placeholder expansion, quiz and progress logic; depends on `theory`, `serde` and `toml`, builds on any OS.
  - `crates/app`: the `escale` binary, a macOS desktop app built on GPUI (git dependency pinned by `rev` in the root `Cargo.toml`).
- Rust: no pin file. The pinned GPUI commit targets Rust 1.100; use current stable.
- `crates/app` targets macOS on Apple Silicon. Full Xcode is not required (`runtime_shaders` feature).
- `prototype/index.html` is a reference only, not built or checked.

## Review references

- Agent instructions: [AGENTS.md](AGENTS.md)
- Issue tracker conventions: [docs/agents/issue-tracker.md](docs/agents/issue-tracker.md)
- Triage labels: [docs/agents/triage-labels.md](docs/agents/triage-labels.md)
- Domain docs layout (`GLOSSARY.md`, `docs/adr/`, created lazily): [docs/agents/domain.md](docs/agents/domain.md)
- Branch base: `main`.

## Checks

| Purpose | Working directory | Command | Scope and prerequisites | Status | Source |
|---|---|---|---|---|---|
| Formatting | . | `cargo fmt --all --check` | Whole workspace; Rust toolchain with rustfmt; any OS | mandatory | Maintainer decision, recorded in this guide |
| Theory tests | . | `cargo test -p theory` | `crates/theory`; Rust toolchain; any OS | mandatory | Maintainer decision, recorded in this guide |
| Theory lint | . | `cargo clippy -p theory --all-targets -- -D warnings` | `crates/theory`; Rust toolchain with clippy; any OS | mandatory | Maintainer decision, recorded in this guide |
| Synth tests | . | `cargo test -p synth` | `crates/synth`; Rust toolchain; any OS | mandatory | Maintainer decision, issue #11 |
| Synth lint | . | `cargo clippy -p synth --all-targets -- -D warnings` | `crates/synth`; Rust toolchain with clippy; any OS | mandatory | Maintainer decision, issue #11 |
| Learning tests | . | `cargo test -p learning` | `crates/learning`; Rust toolchain; any OS | mandatory | Maintainer decision, issue #14 |
| Learning lint | . | `cargo clippy -p learning --all-targets -- -D warnings` | `crates/learning`; Rust toolchain with clippy; any OS | mandatory | Maintainer decision, issue #14 |
| Workspace lint | . | `cargo clippy --all-targets -- -D warnings` | Whole workspace including GPUI; macOS, run unsandboxed | mandatory | Maintainer decision, issue #2 |
| Workspace tests | . | `cargo test` | Whole workspace including GPUI; macOS, run unsandboxed | mandatory | Maintainer decision, issue #2 |
| macOS bundle | crates/app | `cargo bundle --release` | Builds target/release/bundle/osx/eScale.app; macOS, cargo-bundle installed (cargo install cargo-bundle), run unsandboxed | optional | Maintainer decision, issue #8 |

## Sandbox

```sh
command -v cc >/dev/null && command -v curl >/dev/null || { sudo apt-get update && sudo apt-get install -y build-essential curl git; }
command -v cargo >/dev/null || [ -x "$HOME/.cargo/bin/cargo" ] || curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal -c clippy,rustfmt
command -v cargo >/dev/null || sudo ln -sf "$HOME"/.cargo/bin/* /usr/local/bin/
```

This prepares the seven checks that run on any OS (formatting, theory tests, theory lint, synth tests, synth lint, learning tests, learning lint).

## Limits

- **Workspace-wide checks are mandatory and need macOS, unsandboxed.** `crates/app` builds GPUI, whose Linux backend needs system libraries that this guide does not install; building it in the Linux sandbox is unverified. Run the workspace lint and workspace tests with `--no-sandbox` on macOS (Apple Silicon).
- **The Linux sandbox only prepares the seven any-OS checks** (formatting, theory tests, theory lint, synth tests, synth lint, learning tests, learning lint). A run that stays in the sandbox cannot claim the two workspace checks.
- **The sandbox needs network access to Rust's hosts.** Its policy refuses them by default; allow them once: `sbx policy allow network --sandbox <sandbox name> sh.rustup.rs,static.rust-lang.org,index.crates.io,static.crates.io`.
- **The Sandbox script assumes a Debian-based image**, a user with passwordless `sudo`, and `/usr/local/bin` on `PATH`.
- **No Rust toolchain pin.** The sandbox installs current stable; add a `rust-toolchain.toml` to make it reproducible.
- **The app cannot be exercised in a sandbox.** It needs a display, an audio device and a MIDI keyboard; only compilation and unit tests are checkable (the synth is testable, since it only fills buffers).
- **The macOS bundle cannot be built in the Linux sandbox.** `cargo bundle --release` needs macOS, `cargo-bundle` and the GPUI build; it is an optional check, so a run that stays in the sandbox does not claim it.
