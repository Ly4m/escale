# eScale

A native macOS app to learn music theory step by step, with a MIDI keyboard.
The interface and lessons are in French.

Built with Rust and [GPUI](https://github.com/zed-industries/gpui).

## Run

```sh
cargo run
```

Requires a recent stable Rust. Full Xcode is not needed: shaders are compiled at launch.

The theme follows the system appearance: a daytime sky in light mode, a twilight sky in dark mode.
Set `ESCALE_THEME` to force one for the whole run:

```sh
ESCALE_THEME=light cargo run   # day
ESCALE_THEME=dark cargo run    # twilight
```

`prototype/index.html` is the original web prototype, kept as a reference.

## Build the macOS app

Build `eScale.app` with [`cargo-bundle`](https://github.com/burtonageo/cargo-bundle):

```sh
cargo install cargo-bundle          # once
cd crates/app && cargo bundle --release
```

The result is `target/release/bundle/osx/eScale.app` at the workspace root.
Drag it to `/Applications` or the Dock, then launch it like any other app.

The app is unsigned and meant for this Mac only.
If Gatekeeper complains, right-click → Ouvrir.

Progress is shared with `cargo run`: both read and write `~/Library/Application Support/eScale/progress.toml`.

Problems (no audio device, refused MIDI port, unreadable progress) are only printed to the terminal.
To see them, run the executable from a terminal:

```sh
target/release/bundle/osx/eScale.app/Contents/MacOS/escale
```

### Icon

`crates/app/assets/icon/escale.svg` is the source of the icon; the PNGs next to it are what `cargo-bundle` turns into the `.icns`.
After editing the SVG, re-render all ten PNGs (install `rsvg-convert` with `brew install librsvg`):

```sh
cd crates/app/assets/icon
for spec in 16:icon_16x16 32:icon_16x16@2x 32:icon_32x32 64:icon_32x32@2x \
            128:icon_128x128 256:icon_128x128@2x 256:icon_256x256 512:icon_256x256@2x \
            512:icon_512x512 1024:icon_512x512@2x; do
  rsvg-convert -w "${spec%%:*}" -h "${spec%%:*}" escale.svg -o "${spec##*:}.png"
done
```

If the Dock keeps showing an old icon, `touch` the app or log out.

## License

MIT
