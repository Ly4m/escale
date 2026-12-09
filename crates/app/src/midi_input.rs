use std::fmt;

use async_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection};
use synth::{Event, Source};
use theory::midi::{self, NoteEvent};

use crate::audio::Sound;
use crate::picker::{Port, PortId};

const CLIENT_NAME: &str = "eScale";

const CONNECTION_NAME: &str = "eScale input";

#[derive(Debug)]
pub struct OpenError(String);

impl fmt::Display for OpenError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

pub struct Connection {
    events: Receiver<NoteEvent>,
    _port: MidiInputConnection<Forward>,
}

struct Forward {
    events: Sender<NoteEvent>,
    sound: Option<Sound>,
}

impl Connection {
    pub fn events(&self) -> Receiver<NoteEvent> {
        self.events.clone()
    }
}

pub fn scan() -> Vec<Port> {
    let input = match client() {
        Ok(input) => input,
        Err(error) => {
            eprintln!("could not scan the MIDI input ports: {error}");
            return Vec::new();
        }
    };
    input
        .ports()
        .iter()
        .filter_map(|port| {
            let name = input.port_name(port).ok()?;
            Some(Port {
                id: PortId(port.id()),
                name,
            })
        })
        .collect()
}

pub fn open(id: &PortId, sound: Option<Sound>) -> Result<Connection, OpenError> {
    let input = client()?;
    let port = input
        .find_port_by_id(&id.0)
        .ok_or_else(|| OpenError("the port is no longer there".to_owned()))?;
    let (sender, events) = async_channel::unbounded();
    let forward = Forward {
        events: sender,
        sound,
    };
    let connection = input
        .connect(&port, CONNECTION_NAME, forward_note_event, forward)
        .map_err(|error| OpenError(error.to_string()))?;
    Ok(Connection {
        events,
        _port: connection,
    })
}

fn forward_note_event(_timestamp: u64, message: &[u8], forward: &mut Forward) {
    if let Some(event) = midi::parse(message) {
        if let Some(sound) = &forward.sound {
            sound.send(synth_event(event));
        }
        send_without_waiting(&forward.events, event);
    }
}

fn send_without_waiting(events: &Sender<NoteEvent>, event: NoteEvent) {
    let _ = events.try_send(event);
}

fn synth_event(event: NoteEvent) -> Event {
    match event {
        NoteEvent::Down { note, velocity } => Event::Down {
            source: Source::Midi,
            note,
            velocity,
        },
        NoteEvent::Up(note) => Event::Up {
            source: Source::Midi,
            note,
        },
    }
}

fn client() -> Result<MidiInput, OpenError> {
    let mut input = MidiInput::new(CLIENT_NAME).map_err(|error| OpenError(error.to_string()))?;
    input.ignore(Ignore::All);
    Ok(input)
}
