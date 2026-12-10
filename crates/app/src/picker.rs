#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortId(pub String);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub id: PortId,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Pick {
    Keep,
    Open(Opening),
}

#[derive(Debug, PartialEq, Eq)]
#[must_use = "give it back to `Picker::opened` or `Picker::refused`"]
pub struct Opening(Port);

impl Opening {
    pub fn port(&self) -> &Port {
        &self.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rescan {
    Keep,
    Close,
}

#[derive(Debug, Default)]
pub struct Picker {
    ports: Vec<Port>,
    chosen: Option<PortId>,
    list_open: bool,
}

impl Picker {
    pub fn new(ports: Vec<Port>) -> Self {
        Self {
            ports,
            ..Self::default()
        }
    }

    pub fn ports(&self) -> &[Port] {
        &self.ports
    }

    pub fn chosen(&self) -> Option<&Port> {
        let chosen = self.chosen.as_ref()?;
        self.ports.iter().find(|port| port.id == *chosen)
    }

    pub fn is_chosen(&self, port: &Port) -> bool {
        self.chosen.as_ref() == Some(&port.id)
    }

    pub fn is_list_open(&self) -> bool {
        self.list_open
    }

    pub fn open_list(&mut self) {
        self.list_open = true;
    }

    pub fn close_list(&mut self) {
        self.list_open = false;
    }

    pub fn pick(&mut self, id: &PortId) -> Pick {
        self.list_open = false;
        if self.chosen.as_ref() == Some(id) {
            return Pick::Keep;
        }
        let Some(port) = self.ports.iter().find(|port| port.id == *id) else {
            return Pick::Keep;
        };
        self.chosen = None;
        Pick::Open(Opening(port.clone()))
    }

    pub fn opened(&mut self, Opening(port): Opening) {
        self.chosen = Some(port.id);
    }

    pub fn refused(&mut self, _: Opening, rescanned: Vec<Port>) {
        self.chosen = None;
        self.ports = rescanned;
    }

    pub fn rescanned(&mut self, ports: Vec<Port>) -> Rescan {
        self.ports = ports;
        if self.chosen.is_some() && self.chosen().is_none() {
            self.chosen = None;
            Rescan::Close
        } else {
            Rescan::Keep
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn port(id: &str, name: &str) -> Port {
        Port {
            id: PortId(id.to_owned()),
            name: name.to_owned(),
        }
    }

    fn id(id: &str) -> PortId {
        PortId(id.to_owned())
    }

    fn keystep() -> Port {
        port("1", "Arturia KeyStep 37")
    }

    fn circuit() -> Port {
        port("2", "Circuit Tracks")
    }

    fn pick_to_open(picker: &mut Picker, id: &PortId) -> Opening {
        match picker.pick(id) {
            Pick::Open(opening) => opening,
            Pick::Keep => panic!("the pick of {id:?} asked to open nothing"),
        }
    }

    fn connected_to_keystep() -> Picker {
        let mut picker = Picker::new(vec![keystep(), circuit()]);
        let opening = pick_to_open(&mut picker, &id("1"));
        picker.opened(opening);
        picker
    }

    #[test]
    fn at_startup_no_port_is_chosen_and_the_list_is_closed() {
        let picker = Picker::new(vec![keystep(), circuit()]);
        assert_eq!(picker.chosen(), None);
        assert!(!picker.is_list_open());
        assert_eq!(picker.ports(), [keystep(), circuit()]);
    }

    #[test]
    fn at_startup_a_remembered_port_missing_from_the_scan_is_not_opened() {
        let mut picker = Picker::new(vec![keystep(), circuit()]);
        assert_eq!(picker.pick(&id("unplugged")), Pick::Keep);
        assert_eq!(picker.chosen(), None);
        assert!(!picker.is_list_open());
    }

    #[test]
    fn with_no_midi_keyboard_the_list_is_empty() {
        let picker = Picker::new(Vec::new());
        assert_eq!(picker.chosen(), None);
        assert!(picker.ports().is_empty());
    }

    #[test]
    fn the_list_opens_and_closes() {
        let mut picker = Picker::new(vec![keystep()]);
        picker.open_list();
        assert!(picker.is_list_open());
        picker.close_list();
        assert!(!picker.is_list_open());
    }

    #[test]
    fn picking_a_port_closes_the_list_and_asks_to_open_it() {
        let mut picker = Picker::new(vec![keystep(), circuit()]);
        picker.open_list();
        assert_eq!(picker.pick(&id("2")), Pick::Open(Opening(circuit())));
        assert!(!picker.is_list_open());
    }

    #[test]
    fn a_port_is_chosen_once_it_has_opened() {
        let mut picker = Picker::new(vec![keystep(), circuit()]);
        let opening = pick_to_open(&mut picker, &id("1"));
        assert_eq!(picker.chosen(), None);
        picker.opened(opening);
        assert_eq!(picker.chosen(), Some(&keystep()));
        assert!(picker.is_chosen(&keystep()));
        assert!(!picker.is_chosen(&circuit()));
    }

    #[test]
    fn a_refused_port_leaves_the_invitation_and_the_ports_of_the_rescan() {
        let mut picker = Picker::new(vec![keystep(), circuit()]);
        let opening = pick_to_open(&mut picker, &id("1"));
        picker.refused(opening, vec![circuit()]);
        assert_eq!(picker.chosen(), None);
        assert_eq!(picker.ports(), [circuit()]);
    }

    #[test]
    fn picking_the_chosen_port_again_only_closes_the_list() {
        let mut picker = connected_to_keystep();
        picker.open_list();
        assert_eq!(picker.pick(&id("1")), Pick::Keep);
        assert!(!picker.is_list_open());
        assert_eq!(picker.chosen(), Some(&keystep()));
    }

    #[test]
    fn picking_another_port_asks_to_open_it_and_chooses_it_once_opened() {
        let mut picker = connected_to_keystep();
        picker.open_list();
        let opening = pick_to_open(&mut picker, &id("2"));
        assert_eq!(opening.port(), &circuit());
        assert!(!picker.is_list_open());
        picker.opened(opening);
        assert_eq!(picker.chosen(), Some(&circuit()));
        assert!(!picker.is_chosen(&keystep()));
    }

    #[test]
    fn another_port_that_refuses_to_open_brings_back_the_invitation() {
        let mut picker = connected_to_keystep();
        let opening = pick_to_open(&mut picker, &id("2"));
        picker.refused(opening, vec![keystep(), circuit()]);
        assert_eq!(picker.chosen(), None);
        assert!(!picker.is_chosen(&keystep()));
    }

    #[test]
    fn a_rescan_before_any_pick_replaces_the_list() {
        let mut picker = Picker::new(Vec::new());
        assert_eq!(picker.rescanned(vec![keystep()]), Rescan::Keep);
        assert_eq!(picker.ports(), [keystep()]);
        assert_eq!(picker.chosen(), None);
    }

    #[test]
    fn a_rescan_that_finds_the_chosen_port_keeps_it() {
        let mut picker = connected_to_keystep();
        assert_eq!(picker.rescanned(vec![circuit(), keystep()]), Rescan::Keep);
        assert_eq!(picker.chosen(), Some(&keystep()));
        assert_eq!(picker.ports(), [circuit(), keystep()]);
    }

    #[test]
    fn a_rescan_without_the_chosen_port_closes_it_and_brings_back_the_invitation() {
        let mut picker = connected_to_keystep();
        assert_eq!(picker.rescanned(vec![circuit()]), Rescan::Close);
        assert_eq!(picker.chosen(), None);
        assert_eq!(picker.ports(), [circuit()]);
        assert_eq!(picker.rescanned(Vec::new()), Rescan::Keep);
    }

    #[test]
    fn the_chosen_port_is_recognised_by_its_id_not_its_name() {
        let mut picker = connected_to_keystep();
        let renamed = port("1", "KeyStep");
        assert_eq!(picker.rescanned(vec![renamed.clone()]), Rescan::Keep);
        assert_eq!(picker.chosen(), Some(&renamed));

        let namesake = port("7", "KeyStep");
        assert_eq!(picker.rescanned(vec![namesake]), Rescan::Close);
        assert_eq!(picker.chosen(), None);
    }

    #[test]
    fn a_pick_outside_the_last_scan_changes_nothing_but_the_list() {
        let mut picker = connected_to_keystep();
        picker.open_list();
        assert_eq!(picker.pick(&id("404")), Pick::Keep);
        assert!(!picker.is_list_open());
        assert_eq!(picker.chosen(), Some(&keystep()));
    }
}
