# eScale

eScale teaches music theory from zero to one learner, using on-screen instruments and a MIDI keyboard. This glossary fixes the words used in code, tickets and lessons; the interface itself is in French, so each term gives its French wording.

## Language

### Notes

**Semitone**:
The smallest distance between two notes; the octave is divided into 12 of them. French: *demi-ton*.
_Avoid_: Half step, half tone

**Pitch class**:
One of the 12 notes regardless of octave, such as "Do". French: *note* (the lessons do not need a separate word).
_Avoid_: Note name, chroma, tone

**Note**:
A pitch class at a precise octave, such as "Do4"; exactly one key of a keyboard.
_Avoid_: Pitch, key, tone

**Natural note**:
One of the 7 pitch classes that have a name of their own: Do Ré Mi Fa Sol La Si. French: *note naturelle*.
_Avoid_: White note, plain note

**Enharmonic spelling**:
One of the two names of a pitch class that is not natural: its sharp spelling (Do♯) or its flat spelling (Ré♭). French: *enharmonie*.
_Avoid_: Alias, alternate name

**Notation**:
A system for naming pitch classes. There are two: **solfège** (Do Ré Mi) and **letter notation** (C D E). Every note is shown in both.
_Avoid_: Naming scheme, language, locale

**Note colour**:
The single colour assigned to a pitch class, identical on every instrument and in every octave. French: *couleur de la note*.
_Avoid_: Key colour, highlight colour

**Octave**:
The span of 12 semitones from one Do to the next, numbered in scientific pitch notation: the Do in the middle of the keyboard is Do4 / C4, and the number changes at Do. French: *octave*.
_Avoid_: Register; the Arturia/Yamaha numbering (the same key is C3) and the traditional French one (Do3)

### Instruments

**Keyboard**:
The on-screen 37-key piano keyboard. French: *clavier*.
_Avoid_: Piano, keybed

**Held note**:
A note whose key is currently down. French: *note tenue*.
_Avoid_: Pressed note, active note, note on

**Glow**:
The halo in the note colour around a held note's key, which fades after the release. French: *halo*.
_Avoid_: Highlight, aura, shadow

**Last note played**:
The most recent note to go down; it stays shown after its release, until another note goes down. French: *dernière note jouée*.
_Avoid_: Current note, selected note, active note

**MIDI keyboard**:
The learner's physical keyboard, plugged into the computer; the only instrument the app can hear.
_Avoid_: Controller, device, KeyStep (a model, not the concept)

**Synth**:
The app's built-in sound engine: it turns note events into audio, with one timbre. French: *synthé*.
_Avoid_: Sound engine, instrument, player

**Voice**:
One sounding note of the synth, from its key down until it falls silent. Playing the same note twice gives two voices. French: *voix*.
_Avoid_: Channel, note (a note is a pitch, not a sound in progress), oscillator

**Gear**:
The learner's own physical instruments and machines, whether or not the app can hear them. French: *matos*.
_Avoid_: Hardware, equipment, devices

**Neck**:
The on-screen neck of a guitar or ukulele, with its strings and frets. French: *manche*.
_Avoid_: Fretboard, fingerboard

**Tuning**:
The notes of the open strings of a stringed instrument, in tablature order. French: *accordage*.
_Avoid_: String set, setup

**Position**:
A place on a stringed instrument where a note is played: one string at one fret, fret 0 being the open string. French: *case*.
_Avoid_: Fret (a fret is only half of a position), location, spot

### Learning

**Module**:
One unit of the learning path, covering one subject: Notes, Intervalles, Gammes, Accords, Tonalité et progressions, Rythme, in that order. French: *module*.
_Avoid_: Chapter, course, unit; for code, always say "Rust module"

**Completed module**:
A module the learner has marked as done with the button on its last lesson; it survives a relaunch and can be unmarked. French: *module terminé*.
_Avoid_: Finished, mastered, passed

**Lesson**:
One card inside a module: a single idea explained in a few sentences, with a demo. A module holds several lessons. French: *leçon*.
_Avoid_: Card, page, chapter

**Demo**:
The short sequence of notes a lesson plays and lights up to illustrate its idea. French: *démo*.
_Avoid_: Example, playback, sample

**Quiz**:
A series of questions the app corrects by itself, answered on the keyboard, on a neck or on the MIDI keyboard. French: *quiz*.
_Avoid_: Exercise, test, drill

**Gear task**:
Something to do on the learner's own gear, which the app cannot hear; the learner ticks it off. French: *à faire sur ton matos*.
_Avoid_: Exercise, homework, checklist item

**Streak**:
The number of right quiz answers in a row; a wrong answer resets it to 0. French: *série*.
_Avoid_: Combo, run, score

**Best streak**:
The longest streak ever reached; it survives a relaunch and is not reset by Commencer. French: *record*.
_Avoid_: High score, record streak

**Answer method**:
Where the learner answers the quiz: on the MIDI keyboard, on the on-screen keyboard or on the neck. French: *où répondre* (*Clavier MIDI*, *Clavier* or *Manche*).
_Avoid_: Input, mode, answer mode
