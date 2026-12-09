# Hand-written synth on cpal instead of an audio framework

eScale has to be heard: a click or a MIDI key must make a sound that feels tied to the key. We use `cpal` for the audio output and write the synth by hand (a few oscillators, a filter, an envelope, an echo) behind a single "fill this buffer" function, rather than pulling in an audio framework. The timbre is small and already specified by the web prototype, the maintainer wants as few machine resources as possible (see ADR 0001), and owning the fill function keeps latency and real-time behaviour (no allocation, no lock in the audio callback) under our control.

## Considered Options

- **`fundsp`**: a graph-based DSP library. Rejected for now: a larger dependency and a graph model for what is a handful of fixed stages.
- **`rodio`**: plays sources through its own mixer and threads. Rejected: aimed at playing files and streams, with less control over buffer size and the audio callback.
- **`cpal` + hand-written synth**: chosen.

## Consequences

- The synth lives in `crates/synth`, depends only on `theory`, and builds and tests on any OS. `crates/app` owns the `cpal` stream and the event queue.
- The synth is swappable: nothing outside `crates/synth` knows how it makes sound, only `Synth::handle` and `Synth::fill`. Moving to `fundsp` later means replacing that crate's internals.
- We maintain the DSP ourselves (PolyBLEP sawtooth, biquad filter, envelope); new timbres or effects such as reverb are our work.
