use std::sync::Arc;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, SampleFormat, Stream, StreamConfig, SupportedBufferSize};
use crossbeam_queue::ArrayQueue;
use synth::{Event, Synth};

pub const MOUSE_VELOCITY: u8 = 100;

const QUEUE_CAPACITY: usize = 1024;

const PREFERRED_BUFFER_FRAMES: u32 = 256;

#[derive(Clone, Debug)]
pub struct Sound {
    queue: Arc<ArrayQueue<Event>>,
}

impl Sound {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            queue: Arc::new(ArrayQueue::new(capacity)),
        }
    }

    pub fn send(&self, event: Event) {
        let _dropped_when_full = self.queue.push(event);
    }

    fn pop(&self) -> Option<Event> {
        self.queue.pop()
    }
}

pub struct Audio {
    sound: Sound,
    _stream: Stream,
}

impl Audio {
    pub fn sound(&self) -> Sound {
        self.sound.clone()
    }
}

pub fn start() -> Option<Audio> {
    match open() {
        Ok(audio) => Some(audio),
        Err(reason) => {
            eprintln!("no sound: {reason}");
            None
        }
    }
}

fn open() -> Result<Audio, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("no audio output device")?;
    let supported = device
        .default_output_config()
        .map_err(|error| format!("no usable output configuration: {error}"))?;
    if supported.sample_format() != SampleFormat::F32 {
        return Err(format!(
            "the output device wants {} samples, only f32 is supported",
            supported.sample_format()
        ));
    }
    let config = StreamConfig {
        buffer_size: buffer_size(supported.buffer_size()),
        ..supported.config()
    };
    let channels = usize::from(config.channels);
    let mut synth = Synth::new(config.sample_rate);
    let sound = Sound::with_capacity(QUEUE_CAPACITY);
    let events = sound.clone();
    let stream = device
        .build_output_stream(
            config,
            move |data: &mut [f32], _| {
                while let Some(event) = events.pop() {
                    synth.handle(event);
                }
                synth.fill(data, channels);
            },
            |error| eprintln!("sound stopped: {error}"),
            None,
        )
        .map_err(|error| format!("could not open the output stream: {error}"))?;
    stream
        .play()
        .map_err(|error| format!("could not start the output stream: {error}"))?;
    Ok(Audio {
        sound,
        _stream: stream,
    })
}

fn buffer_size(supported: &SupportedBufferSize) -> BufferSize {
    match *supported {
        SupportedBufferSize::Range { min, max }
            if (min..=max).contains(&PREFERRED_BUFFER_FRAMES) =>
        {
            BufferSize::Fixed(PREFERRED_BUFFER_FRAMES)
        }
        _ => BufferSize::Default,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use synth::Source;
    use theory::Note;

    fn down(midi: u8) -> Event {
        Event::Down {
            source: Source::Mouse,
            note: Note::from_midi(midi),
            velocity: MOUSE_VELOCITY,
        }
    }

    #[test]
    fn sending_to_a_full_queue_drops_the_event_without_blocking() {
        let sound = Sound::with_capacity(2);
        sound.send(down(60));
        sound.send(down(62));
        sound.send(down(64));
        assert_eq!(sound.pop(), Some(down(60)));
        assert_eq!(sound.pop(), Some(down(62)));
        assert_eq!(sound.pop(), None);
    }

    #[test]
    fn a_clone_feeds_the_same_queue() {
        let sound = Sound::with_capacity(2);
        sound.clone().send(down(60));
        assert_eq!(sound.pop(), Some(down(60)));
    }

    #[test]
    fn a_fixed_buffer_is_asked_for_only_when_the_range_allows_it() {
        let range = |min, max| SupportedBufferSize::Range { min, max };
        assert_eq!(buffer_size(&range(64, 4096)), BufferSize::Fixed(256));
        assert_eq!(buffer_size(&range(512, 4096)), BufferSize::Default);
        assert_eq!(buffer_size(&range(16, 128)), BufferSize::Default);
        assert_eq!(
            buffer_size(&SupportedBufferSize::Unknown),
            BufferSize::Default
        );
    }
}
