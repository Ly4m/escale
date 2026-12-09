use std::f32::consts::TAU;

use theory::Note;

use crate::{
    ATTACK_PEAK, ATTACK_SECONDS, FILTER_END_MIN_HZ, FILTER_END_RATIO, FILTER_Q,
    FILTER_START_MAX_HZ, FILTER_START_RATIO, FILTER_UPDATE_INTERVAL_SAMPLES,
    KEY_DOWN_TO_SILENT_SECONDS, RELEASE_SECONDS, SAW_DETUNE_CENTS, SAW_GAIN, SILENT_LEVEL,
    SINE_GAIN, Source, TRIANGLE_GAIN,
};

#[derive(Clone, Copy)]
pub(crate) struct Params {
    pub sample_rate: f32,
    attack_samples: u32,
    decay_samples: u32,
    release_samples: u32,
    attack_factor: f32,
    decay_factor: f32,
    saw_ratio: f32,
}

impl Params {
    pub fn new(sample_rate: f32) -> Self {
        let attack_samples = ((ATTACK_SECONDS * sample_rate).round() as u32).max(1);
        let total_decay =
            ((KEY_DOWN_TO_SILENT_SECONDS * sample_rate).round() as u32).max(attack_samples + 1);
        let decay_samples = total_decay - attack_samples;
        Self {
            sample_rate,
            attack_samples,
            decay_samples,
            release_samples: ((RELEASE_SECONDS * sample_rate).round() as u32).max(1),
            attack_factor: (ATTACK_PEAK / SILENT_LEVEL).powf(1.0 / attack_samples as f32),
            decay_factor: (SILENT_LEVEL / ATTACK_PEAK).powf(1.0 / decay_samples as f32),
            saw_ratio: 2f32.powf(SAW_DETUNE_CENTS / 1200.0),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Stage {
    #[default]
    Free,
    Attack,
    Held,
    Released,
}

pub(crate) struct Voice {
    pub source: Source,
    pub note: Note,
    stage: Stage,
    level: f32,
    velocity_gain: f32,
    level_multiplier: f32,
    stage_samples_left: u32,
    samples_since_key_down: u32,
    triangle_sine_phase: f32,
    triangle_sine_step: f32,
    saw_phase: f32,
    saw_step: f32,
    cutoff_start: f32,
    cutoff_end: f32,
    filter: Biquad,
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn low_pass(&mut self, cutoff: f32, sample_rate: f32) {
        let w0 = TAU * cutoff / sample_rate;
        let (sin, cos) = w0.sin_cos();
        let alpha = sin / (2.0 * FILTER_Q);
        let a0 = 1.0 + alpha;
        self.b0 = (1.0 - cos) / 2.0 / a0;
        self.b1 = (1.0 - cos) / a0;
        self.a1 = -2.0 * cos / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn process(&mut self, input: f32) -> f32 {
        let output = self.b0 * input + self.z1;
        self.z1 = self.b1 * input - self.a1 * output + self.z2;
        self.z2 = self.b0 * input - self.a2 * output;
        output
    }
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            source: Source::Mouse,
            note: Note::from_midi(0),
            stage: Stage::Free,
            level: 0.0,
            velocity_gain: 0.0,
            level_multiplier: 1.0,
            stage_samples_left: 0,
            samples_since_key_down: 0,
            triangle_sine_phase: 0.0,
            triangle_sine_step: 0.0,
            saw_phase: 0.0,
            saw_step: 0.0,
            cutoff_start: 0.0,
            cutoff_end: 0.0,
            filter: Biquad::default(),
        }
    }
}

impl Voice {
    pub fn is_active(&self) -> bool {
        self.stage != Stage::Free
    }

    pub fn is_key_down(&self) -> bool {
        matches!(self.stage, Stage::Attack | Stage::Held)
    }

    pub fn amplitude(&self) -> f32 {
        if self.is_active() {
            self.level * self.velocity_gain
        } else {
            0.0
        }
    }

    pub fn start(&mut self, p: &Params, source: Source, note: Note, velocity: u8) {
        let freq = note.frequency();
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        let nyquist_cap = 0.45 * p.sample_rate;
        *self = Voice {
            source,
            note,
            stage: Stage::Attack,
            level: SILENT_LEVEL,
            velocity_gain: v * v,
            level_multiplier: p.attack_factor,
            stage_samples_left: p.attack_samples,
            triangle_sine_step: freq / p.sample_rate,
            saw_step: freq * p.saw_ratio / p.sample_rate,
            cutoff_start: (freq * FILTER_START_RATIO)
                .min(FILTER_START_MAX_HZ)
                .min(nyquist_cap),
            cutoff_end: (freq * FILTER_END_RATIO)
                .max(FILTER_END_MIN_HZ)
                .min(nyquist_cap),
            ..Voice::default()
        };
    }

    pub fn release(&mut self, p: &Params) {
        self.stage = Stage::Released;
        self.stage_samples_left = p.release_samples;
        self.level_multiplier =
            (SILENT_LEVEL / self.level.max(SILENT_LEVEL)).powf(1.0 / p.release_samples as f32);
    }

    pub fn next_sample(&mut self, p: &Params) -> f32 {
        if self.stage == Stage::Free {
            return 0.0;
        }
        if (self.samples_since_key_down as usize).is_multiple_of(FILTER_UPDATE_INTERVAL_SAMPLES) {
            self.update_filter(p);
        }
        let raw = TRIANGLE_GAIN * triangle(self.triangle_sine_phase)
            + SINE_GAIN * (TAU * self.triangle_sine_phase).sin()
            + SAW_GAIN * saw(self.saw_phase, self.saw_step);
        self.triangle_sine_phase = wrap(self.triangle_sine_phase + self.triangle_sine_step);
        self.saw_phase = wrap(self.saw_phase + self.saw_step);

        let filtered = self.filter.process(raw);

        let out = filtered * self.level * self.velocity_gain;
        self.samples_since_key_down = self.samples_since_key_down.saturating_add(1);
        self.advance_envelope(p);
        out
    }

    fn advance_envelope(&mut self, p: &Params) {
        self.level *= self.level_multiplier;
        self.stage_samples_left -= 1;
        if self.stage_samples_left > 0 {
            return;
        }
        match self.stage {
            Stage::Attack => {
                self.stage = Stage::Held;
                self.level = ATTACK_PEAK;
                self.level_multiplier = p.decay_factor;
                self.stage_samples_left = p.decay_samples;
            }
            Stage::Held | Stage::Released => self.stage = Stage::Free,
            Stage::Free => {}
        }
    }

    fn update_filter(&mut self, p: &Params) {
        let sweep = (KEY_DOWN_TO_SILENT_SECONDS * p.sample_rate).max(1.0);
        let t = (self.samples_since_key_down as f32 / sweep).min(1.0);
        let cutoff = self.cutoff_start * (self.cutoff_end / self.cutoff_start).powf(t);
        self.filter.low_pass(cutoff, p.sample_rate);
    }
}

fn wrap(phase: f32) -> f32 {
    if phase >= 1.0 { phase - 1.0 } else { phase }
}

fn triangle(phase: f32) -> f32 {
    4.0 * (phase - 0.5).abs() - 1.0
}

fn saw(phase: f32, step: f32) -> f32 {
    2.0 * phase - 1.0 - poly_blep(phase, step)
}

fn poly_blep(phase: f32, step: f32) -> f32 {
    if phase < step {
        let t = phase / step;
        2.0 * t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}
