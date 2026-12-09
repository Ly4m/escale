# Native app in Rust and GPUI instead of the web prototype

eScale started as a working single-file web prototype, and its goal is to learn music, not to build software. We still rewrite it as a native macOS app in Rust with GPUI, because the maintainer wants a truly native application that uses as few machine resources as possible; a browser or a webview runs a whole web engine for one small window.

## Considered Options

- **PWA installed from Chrome**: the prototype plus Web MIDI. Fastest path, no native code. Rejected: runs inside a browser engine.
- **Tauri**: keep the web interface, with Rust behind it for theory and MIDI (the macOS webview has no Web MIDI). Rejected: still a webview, not a native interface.
- **GPUI**: chosen.

## Consequences

- Everything in the prototype is rewritten; nothing is reused but its content, look and behaviour.
- GPUI is pre-1.0, moved to its own repository in December 2026 and has no usable crates.io release. It is pinned to a git `rev` that stays fixed for the first version; upgrading it may break the build.
