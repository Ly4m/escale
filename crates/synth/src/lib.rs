//! Polyphonic synth: note events in, interleaved audio samples out.
//!
//! The whole engine sits behind [`Synth::handle`] and [`Synth::fill`]. All
//! allocation happens in [`Synth::new`]; the two other calls never allocate,
//! lock or do I/O, so they are safe to call from an audio callback.

mod voice;

use theory::Note;
use voice::{Params, Voice};

/// Where a note event comes from. Voices are tracked per source so that a key
/// released on the MIDI keyboard does not cut a note held with the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Mouse,
    Midi,
    /// A lesson demo played by the app itself.
    Demo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A key goes down. `velocity` is in `1..=127`.
    Down {
        source: Source,
        note: Note,
        velocity: u8,
    },
    /// A key goes up: releases every held voice of that source and note.
    Up { source: Source, note: Note },
    /// Releases every held voice of that source.
    ReleaseAll(Source),
}

pub const VOICES: usize = 32;

pub const TRIANGLE_GAIN: f32 = 1.0;
pub const SINE_GAIN: f32 = 0.6;
pub const SAW_GAIN: f32 = 0.08;
pub const SAW_DETUNE_CENTS: f32 = 7.0;

pub const FILTER_Q: f32 = 0.707;
pub const FILTER_START_MAX_HZ: f32 = 4000.0;
pub const FILTER_START_RATIO: f32 = 6.0;
pub const FILTER_END_MIN_HZ: f32 = 300.0;
pub const FILTER_END_RATIO: f32 = 1.5;
pub const FILTER_UPDATE_INTERVAL_SAMPLES: usize = 32;

pub const SILENT_LEVEL: f32 = 0.0001;
pub const ATTACK_PEAK: f32 = 0.35;
pub const ATTACK_SECONDS: f32 = 0.012;
pub const KEY_DOWN_TO_SILENT_SECONDS: f32 = 1.6;
pub const RELEASE_SECONDS: f32 = 0.25;

pub const ECHO_SECONDS: f32 = 0.32;
pub const ECHO_FEEDBACK: f32 = 0.28;
pub const ECHO_WET: f32 = 0.22;
pub const MASTER_GAIN: f32 = 0.5;

pub struct Synth {
    params: Params,
    voices: Vec<Voice>,
    echo: Vec<f32>,
    echo_pos: usize,
}

impl Synth {
    /// Builds a synth for `sample_rate` hertz. All allocation happens here.
    pub fn new(sample_rate: u32) -> Self {
        let params = Params::new(sample_rate.max(1) as f32);
        let echo_len = ((ECHO_SECONDS * params.sample_rate).round() as usize).max(1);
        Self {
            params,
            voices: (0..VOICES).map(|_| Voice::default()).collect(),
            echo: vec![0.0; echo_len],
            echo_pos: 0,
        }
    }

    /// Applies one note event. Never allocates.
    pub fn handle(&mut self, event: Event) {
        match event {
            Event::Down {
                source,
                note,
                velocity,
            } => {
                let slot = self.free_or_quietest();
                self.voices[slot].start(&self.params, source, note, velocity);
            }
            Event::Up { source, note } => {
                for voice in &mut self.voices {
                    if voice.is_key_down() && voice.source == source && voice.note == note {
                        voice.release(&self.params);
                    }
                }
            }
            Event::ReleaseAll(source) => {
                for voice in &mut self.voices {
                    if voice.is_key_down() && voice.source == source {
                        voice.release(&self.params);
                    }
                }
            }
        }
    }

    /// Overwrites `frames` with interleaved samples, the same mono sample on
    /// each of the `channels` channels. Never allocates.
    pub fn fill(&mut self, frames: &mut [f32], channels: usize) {
        if channels == 0 {
            return;
        }
        let mut whole_frames = frames.chunks_exact_mut(channels);
        for frame in &mut whole_frames {
            let mut sum = 0.0;
            for voice in &mut self.voices {
                sum += voice.next_sample(&self.params);
            }
            let master = MASTER_GAIN * sum;
            let delayed = self.echo[self.echo_pos];
            self.echo[self.echo_pos] = master + ECHO_FEEDBACK * delayed;
            self.echo_pos += 1;
            if self.echo_pos == self.echo.len() {
                self.echo_pos = 0;
            }
            let out = (master + ECHO_WET * delayed).tanh();
            frame.fill(out);
        }
        whole_frames.into_remainder().fill(0.0);
    }

    fn free_or_quietest(&self) -> usize {
        let mut best = 0;
        let mut best_amplitude = f32::INFINITY;
        for (i, voice) in self.voices.iter().enumerate() {
            let amplitude = voice.amplitude();
            if amplitude < best_amplitude {
                best = i;
                best_amplitude = amplitude;
            }
        }
        best
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.is_active()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    fn down(source: Source, midi: u8, velocity: u8) -> Event {
        Event::Down {
            source,
            note: Note::from_midi(midi),
            velocity,
        }
    }

    fn render(synth: &mut Synth, seconds: f32) -> Vec<f32> {
        let mut out = vec![0.0; (seconds * RATE as f32) as usize];
        synth.fill(&mut out, 1);
        out
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |m, s| s.abs().max(m))
    }

    #[test]
    fn silent_without_events() {
        let mut synth = Synth::new(RATE);
        let mut buffer = vec![1.0; 512];
        synth.fill(&mut buffer, 2);
        assert!(buffer.iter().all(|s| *s == 0.0));
    }

    #[test]
    fn same_sample_on_every_channel() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 69, 100));
        let mut buffer = vec![0.0; 2048 * 2];
        synth.fill(&mut buffer, 2);
        assert!(peak(&buffer) > 0.0);
        assert!(buffer.chunks(2).all(|f| f[0] == f[1]));
    }

    #[test]
    fn full_chord_with_echo_stays_in_range() {
        let mut synth = Synth::new(RATE);
        for i in 0..VOICES as u8 {
            synth.handle(down(Source::Midi, 36 + i, 127));
        }
        let out = render(&mut synth, 2.0);
        assert!(out.iter().all(|s| (-1.0..=1.0).contains(s)));
        assert!(peak(&out) > 0.5, "the chord is audible");
    }

    #[test]
    fn released_voice_falls_silent_within_the_release_time() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 60, 100));
        render(&mut synth, 0.1);
        synth.handle(Event::Up {
            source: Source::Mouse,
            note: Note::from_midi(60),
        });
        render(&mut synth, RELEASE_SECONDS - 0.02);
        assert_eq!(synth.active_voices(), 1, "still fading");
        render(&mut synth, 0.03);
        assert_eq!(synth.active_voices(), 0, "slot freed");
    }

    #[test]
    fn held_voice_falls_silent_after_the_decay() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 60, 100));
        render(&mut synth, KEY_DOWN_TO_SILENT_SECONDS - 0.05);
        assert_eq!(synth.active_voices(), 1);
        render(&mut synth, 0.1);
        assert_eq!(synth.active_voices(), 0);
    }

    #[test]
    fn velocity_scales_loudness_squared() {
        let peak_at = |velocity| {
            let mut synth = Synth::new(RATE);
            synth.handle(down(Source::Mouse, 60, velocity));
            peak(&render(&mut synth, 0.2))
        };
        let ratio = peak_at(127) / peak_at(40);
        let expected = (127.0f32 / 40.0).powi(2);
        assert!(
            (ratio / expected - 1.0).abs() < 0.05,
            "ratio {ratio}, expected about {expected}"
        );
    }

    #[test]
    fn key_up_only_releases_its_own_source() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 60, 100));
        synth.handle(down(Source::Midi, 60, 100));
        synth.handle(Event::Up {
            source: Source::Midi,
            note: Note::from_midi(60),
        });
        render(&mut synth, RELEASE_SECONDS + 0.05);
        assert_eq!(synth.active_voices(), 1);
        assert!(
            synth
                .voices
                .iter()
                .any(|v| v.is_key_down() && v.source == Source::Mouse)
        );
    }

    #[test]
    fn key_up_releases_every_voice_of_the_note() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Midi, 60, 100));
        synth.handle(down(Source::Midi, 60, 100));
        synth.handle(Event::Up {
            source: Source::Midi,
            note: Note::from_midi(60),
        });
        render(&mut synth, RELEASE_SECONDS + 0.05);
        assert_eq!(synth.active_voices(), 0);
    }

    #[test]
    fn release_all_midi_spares_the_mouse() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 60, 100));
        synth.handle(down(Source::Midi, 64, 100));
        synth.handle(down(Source::Midi, 67, 100));
        synth.handle(Event::ReleaseAll(Source::Midi));
        render(&mut synth, RELEASE_SECONDS + 0.05);
        assert_eq!(synth.active_voices(), 1);
        assert!(
            synth
                .voices
                .iter()
                .any(|v| v.is_key_down() && v.source == Source::Mouse)
        );
    }

    #[test]
    fn a_demo_key_up_does_not_release_a_mouse_voice_of_the_same_note() {
        let mut synth = Synth::new(RATE);
        synth.handle(down(Source::Mouse, 60, 100));
        synth.handle(down(Source::Demo, 60, 100));
        synth.handle(Event::Up {
            source: Source::Demo,
            note: Note::from_midi(60),
        });
        render(&mut synth, RELEASE_SECONDS + 0.05);
        assert_eq!(synth.active_voices(), 1);
        assert!(
            synth
                .voices
                .iter()
                .any(|v| v.is_key_down() && v.source == Source::Mouse)
        );
    }

    #[test]
    fn a_33rd_key_down_still_sounds() {
        let mut synth = Synth::new(RATE);
        for i in 0..VOICES as u8 {
            synth.handle(down(Source::Midi, 36 + i, 1));
        }
        render(&mut synth, 0.05);
        synth.handle(down(Source::Mouse, 100, 127));
        assert_eq!(synth.active_voices(), VOICES);
        assert!(
            synth
                .voices
                .iter()
                .any(|v| v.is_key_down() && v.note == Note::from_midi(100))
        );
        assert!(peak(&render(&mut synth, 0.05)) > 0.05);
    }

    #[test]
    fn high_notes_stay_finite_at_low_sample_rates() {
        let mut synth = Synth::new(8_000);
        synth.handle(down(Source::Mouse, 120, 127));
        let mut out = vec![0.0; 8_000];
        synth.fill(&mut out, 1);
        assert!(out.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }
}
