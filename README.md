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

## License

MIT
