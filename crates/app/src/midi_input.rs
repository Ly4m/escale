use std::fmt;

use async_channel::{Receiver, Sender};
use midir::{Ignore, MidiInput, MidiInputConnection};
use theory::midi::{self, NoteEvent};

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
    _port: MidiInputConnection<Sender<NoteEvent>>,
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

pub fn open(id: &PortId) -> Result<Connection, OpenError> {
    let input = client()?;
    let port = input
        .find_port_by_id(&id.0)
        .ok_or_else(|| OpenError("the port is no longer there".to_owned()))?;
    let (sender, events) = async_channel::unbounded();
    let connection = input
        .connect(&port, CONNECTION_NAME, forward_note_event, sender)
        .map_err(|error| OpenError(error.to_string()))?;
    Ok(Connection {
        events,
        _port: connection,
    })
}

/// Runs on the MIDI thread for every message of the port. It must never wait:
/// the channel is unbounded, so `try_send` only fails once the receiving end
/// is gone, and then the event has nowhere to go anyway.
fn forward_note_event(_timestamp: u64, message: &[u8], events: &mut Sender<NoteEvent>) {
    if let Some(event) = midi::parse(message) {
        let _ = events.try_send(event);
    }
}

fn client() -> Result<MidiInput, OpenError> {
    let mut input = MidiInput::new(CLIENT_NAME).map_err(|error| OpenError(error.to_string()))?;
    input.ignore(Ignore::All);
    Ok(input)
}
