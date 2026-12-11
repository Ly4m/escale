# What the learner's gear can do

Research for [issue #26](https://github.com/Ly4m/escale/issues/26), part of the map in [issue #16](https://github.com/Ly4m/escale/issues/16).

Question: what do the Arturia KeyStep and the Novation Circuit Tracks offer that gear tasks can use for intervals, scales, chords, progressions and rhythm, and what are these functions called on each machine?

Function names are given **in bold exactly as the manual prints them**; the panels of both machines are labelled in English, so a French gear task should quote the English label.

## Sources

All three are manufacturer manuals, read in full for the sections cited.

| Short name | Document | Where |
|---|---|---|
| **KS37** | Arturia, *User Manual KeyStep 37*, product version 1.0, revision date 17 December 2020 (file `keystep-37_Manual_1_1_EN.pdf`) | <https://www.arturia.com/api/download/products/keystep-37/manual/keystep-37_Manual_1_1_EN.pdf> |
| **KS** | Arturia, *User Manual KeyStep*, product version 1.1, revision date 3 September 2019 (file `KeyStep_Manual_1_1_2_EN.pdf`) | <https://www.arturia.com/api/download/products/keystep/manual/KeyStep_Manual_1_1_2_EN.pdf> |
| **CT** | Novation, *Circuit Tracks User Guide*, Version 2, © 2020 Focusrite Audio Engineering Limited | <https://fael-downloads-prod.focusrite.com/customer/prod/downloads/Circuit%20Tracks%20User%20Guide%20Version%202%20-%20EN.pdf> |

Page numbers are the numbers printed on the manual pages.

## Answer in short

| Need | KeyStep 37 | Original KeyStep (32 keys) | Circuit Tracks |
|---|---|---|---|
| Scales | **Scale**: Chromatic, Major, Minor, Blues, User, with a root note | none | **Scales** view: 16 scales and a root note; the pads show only the notes of the scale |
| Chords | **Chord** mode: 11 preset chord types and a user chord, from one key | **Chord** mode: one memorised chord, moved in parallel | no chord function; up to 6 notes played by hand or per step |
| Arpeggio | **Arp**, 8 modes | **Arp**, 8 modes | none |
| Sequencer | **Seq**: 8 sequences, 64 steps, 8 notes per step | same | Patterns of 16 or 32 steps per track, chained |
| Transposition | **Oct -** / **Oct +**; **Transpose** of a running sequence; scale root | **Oct -** / **Oct +**; **Transpose** | Octave buttons; **Pattern Octave**; root note in **Scales** |
| Tempo | **Rate** knob, **Tap**, 30 to 240 BPM | same | **Tempo/Swing**, 40 to 240 BPM, tap tempo |
| Metronome | none | none | **Click**: a tick on every quarter note |
| Rhythm | **Time Div**, **Swing**, **Gate**, rests and ties | same | Sync rate per track, **Swing**, four drum tracks on a 16-step grid |

Neither KeyStep makes any sound of its own: it is a controller, heard only through what it is plugged into (KS37 p.4-7, "USB MIDI keyboard controller"). The Circuit Tracks has its own synths and drums.

## Arturia KeyStep 37

### Scales: **Scale**

- Five choices: **Chromatic**, **Major**, **Minor**, **Blues** and **User** (KS37 §1.4.2 p.6; §3.6.6 p.36 prints them as "Chrom, Major, Minor, Blues" and "User").
- How to reach it: hold **Shift** and press the key under the wanted name in the **Scale** group silkscreened above the keyboard (KS37 §3.6 p.30, §3.6.5.1 p.34). The chart gives "Shift + Key (42 to 45)" for Chrom/Major/Minor/Blues and "Shift + Key (46)" for User (§3.6.6 p.36).
- Notes of each scale on C (KS37 §3.6.5.1 p.34): Major C D E F G A B; Minor C D E♭ F G A♭ B♭ (natural minor); Blues C E♭ F G♭ G B♭.
- It is a filter, not a display: "everything – what you play on the keyboard, a running arpeggio, the currently selected sequence – will play in that scale" (p.34). Keys outside the scale are moved onto a scale note: in Major "the black key that normally plays C# now plays C natural" (p.34). So with a scale on, the black keys stop being the notes the learner sees.
- Root: "pressing Shift and holding down the Scale key and then selecting a new root in the first octave of the keyboard"; the LED of the root stays lit blue (KS37 §3.6.5.2 p.35). Available for Major, Minor and Blues.
- **User** scale: hold **Shift**, press and keep **Scale > User**, then switch notes off among the 12 keys of the lower octave, whose LEDs are purple while active (KS37 §3.6.5.3 p.35-36). This is the only way to get any other scale (pentatonic, a mode, harmonic minor).
- Not available: any named scale beyond those three; a view of which notes belong to a scale, apart from the User scale editor.
- The scale choice is not stored in a sequence (KS37 §4.2.5 p.43).

### Chords: **Chord** mode

- "KeyStep 37 takes a single note and builds a chord from it" (KS37 §3.1 p.22).
- On and off: hold **Shift** and press **Hold** (labelled Hold / Chord); the **Chord** button goes from dim to bright orange. Turning the **Type** knob also switches it on (KS37 §3.1.1 p.22). The **Chord** button alone only switches the four knobs between chord editing and CC sending.
- **Type** knob, twelve positions as shown on the display: **USr, Oct, 5th, sus, min, m7, m9, m11, M, M7, M9, M11** (KS37 §3.1.2 p.23). Fully counter-clockwise is off.
- User chord: hold the **Chord** button and play a chord; this is "User Chord Mode" (§3.1.1 p.22).
- **Notes** knob: number of notes, 2 to 16, the chord being repeated over up to 4 octaves (§3.1.3 p.24). At the minimum only "the root note and the second note of the currently selected Chord type" sound.
- **Vel>Notes** knob: how far velocity decides the number of notes (§3.1.4 p.25).
- **Strum** knob: centre plays the notes together, right strums upward from the lowest note, left downward from the highest (§3.1.5 p.26).
- The chords follow the scale: "You can alter the tonality of the chords being generated with the scale option" (§3.1.1 p.22); "the actual notes you hear will depend on the current settings of the Chord knobs and the current Scale" (§3.1.6 p.27).
- Not available: diminished, augmented, dominant 7th (major triad with minor 7th), 6th chords, and inversions as preset types; the manual does not say which notes "sus" adds (sus2 or sus4).

### Arpeggiator: **Arp**

- Set the **Seq / Arp** toggle switch to **Arp**, choose a mode with the **Seq / Arp Mode** encoder, press **Play/Pause**, hold keys (KS37 §5.3.1 p.47).
- Eight modes: **Up, Down, Inclusive, Exclusive, Random, Walk, Pattern, Order**, shown as Up, Dwn, Inc, Exc, Rand, Walk, Pattern, Order (KS37 §2.3.2 p.20, §5.3 p.48-49). Up plays bottom to top; Order plays the notes in the order they were pressed.
- **Hold** keeps the arpeggio running after the keys are released; up to 32 notes (§2.3.4 p.21).
- Octave range of the arpeggio: **Shift** + **Oct -** or **Oct +** (§5.5 p.50).
- With Chord mode on, each arpeggiated note becomes the root of a chord (§3.1.6 p.27).

### Sequencer: **Seq**

- 8 sequences of up to 64 steps, up to 8 notes per step (KS37 §4 p.37).
- Step recording: toggle on **Seq**, press **Record**, play one or several keys, lift all fingers to go to the next step, press **Stop** to finish. Pressing Record erases the sequence in that slot (§4.2.1 p.38).
- Rest: press **Tap** (labelled Tap, Rest / Tie). Tie: keep the keys down and press **Tap** (§4.2.1.1-2 p.38-39).
- Real-time recording: hold **Record** and press **Play**; notes are quantised to the nearest step; it cannot lengthen a sequence (§4.2.2 p.41).
- Length: hold **Record** and press one of the first 16 keys, repeatedly to add up (§4.2.3 p.42).
- A chord progression can therefore be step-recorded, one chord per step, and looped.

### Transposition

- **Oct -** / **Oct +**: shift the keyboard by octaves, up to 4 either way; both together reset (KS37 §1.6.7 p.12, §2.1.6 p.17).
- **Transpose** mode: hold **Shift** and press **Oct -** (the label under it reads Transpose); the keys then transpose the running sequence, by any interval (§3.2.1 p.27). It exists only in Seq mode.
- **Kbd Play** mode: **Shift** + **Oct +**; the keys play over the running sequence instead (§3.2.2 p.28). The two modes exclude each other.
- The scale root (above) moves a scale while keeping its intervals; the manual calls it "intelligent transpose" (§3.6.5.2 p.35).

### Tempo and rhythm

- **Rate** knob or **Tap** button, 30 to 240 BPM; **Shift** + **Rate** for the decimals (KS37 §1.6.1.4 p.10, §2.2.4 p.19). The display shows the BPM.
- No metronome: the manual describes none, and advises slaving a drum machine to hear the downbeat while recording (§4.2.2 p.41). The **Tap** button blinks on the beat (§4.2.2.4 p.42), a visual pulse only.
- **Time Div** encoder: the note value of one step, eight settings, "quarter notes (one step per beat), eighth notes (two steps per beat), and so on. Triplet values are offered as well (1/4T, 1/8T, etc.)" (§1.6.1.3 p.9, §2.2.5 p.19).
- **Swing**: **Shift** + key, nine settings: Off, 52, 54, 57, 60, 63, 67, 71, 75 (§3.6.3 p.31).
- **Gate**: **Shift** + key, 10 % to 90 % (§3.6.2 p.31).
- Not available: time signatures, accents on a beat, a count-in.

## Original KeyStep (32 keys): the differences

The KS37 manual lists them itself in §1.4 "KeyStep and KeyStep 37" (p.5-6); the KS manual confirms each.

| Function | Original KeyStep |
|---|---|
| Keys | 32, and no row of LEDs above the keys (KS37 §1.4 p.5) |
| Scale | **None.** "A new Scale option" is a KeyStep 37 addition (KS37 §1.4.2 p.6); the KS manual has no scale function and its Shift chart lists none (KS §3.4 p.22) |
| Chord mode | Chord memory only: hold **Shift** then **Hold**, play up to 16 notes, release. The next key plays that chord; "the lowest note you entered will be the center key for transposition". No Type, Notes, Vel>Notes or Strum knobs. "Chord memory is not saved when KeyStep is powered down" (KS §3.1 p.17) |
| Chord mode and sequencer | Disabled while the keyboard is in Transpose mode; usable in Kbd Play mode (KS §3.1.1.2 p.18) |
| Arp modes | **Up, Down, Inclusive, Exclusive, Random, Order, Up x2, Down x2**: no Walk, no Pattern (KS §2.3.2 p.15) |
| Sequencer | Same 8 sequences, 64 steps, 8 notes per step (KS §4 p.23); no Mono or Overdub keys (KS37 §1.4.1 p.5) |
| Tempo | Same 30 to 240 BPM, **Rate** and **Tap** (KS §1.2.1.4 p.7); **Shift** + **Rate** snaps to whole BPM instead of giving decimals (KS §3.4 p.22) |
| Swing | 11 settings, Off then 53 to 75 % (KS §3.3.2 p.19) |
| Time Div, Gate, Oct -/+, Transpose, Kbd Play | Same names and same access (KS §2.2.5 p.14, §3.4 p.22) |
| Metronome | None |

Consequence: on the original KeyStep the chord memory moves one fixed shape in parallel, so playing it along a scale gives chords of a single quality, not the chords of the key.

## Novation Circuit Tracks

Two synth tracks (**Synth 1**, **Synth 2**, 6 notes of polyphony each), two **MIDI** tracks and four **Drum** tracks (CT Key Features; p.36).

### How the pads are laid out in a scale

- Select **Synth 1** or **Synth 2**, then **Note**: this is **Note View**. The two lower rows of the 4 x 8 grid are the synth keyboard, the two upper rows show the 16 steps of the pattern (CT "Playing a Synth" p.28).
- In every scale but Chromatic the lower row (pads 25 to 32) holds one octave of the scale and the row above it (pads 17 to 24) the octave above. "The highest note of the lower octave (Pad 32) is the always the same as the lowest note of the higher octave (Pad 17)", so two ascending octaves are pads 25 to 32 then 18 to 24 (p.29). The lowest and highest note of each octave, the root, are lit paler than the others (p.28).
- Only the notes of the scale have a pad: a wrong note cannot be played. Scales with fewer than eight notes exist ("not all these scales contain eight notes", p.31); the guide does not draw the layout for those.
- **Chromatic** is the exception: 12 notes on a one-octave keyboard laid out like a piano, the lower row for C D E F G A B C and the upper row for C# D# F# G# A# with unlit gaps (p.32-33).
- **Expanded Note View**: **Shift** + **Note**, or **Note** again; the step display is replaced by two more octaves (two octaves in all in Chromatic) (p.29-30, p.33).
- Octave buttons (the up and down arrows): move the keyboard; total range 10 octaves (p.29).

### **Scales** view

- Press **Scales** (CT "Scales" p.31). The two upper rows are the **keynote selection**, a one-octave piano (pads 9 to 15 = C D E F G A B, pads 2, 3, 5, 6, 7 = C# D# F# G# A#); pads that belong to the current scale are bright, the others dim (p.32). The two lower rows are the **scale selection**.
- The 16 scales, with their pad and their notes on C (table p.32):

| Pad | Name printed | Notes on C |
|---|---|---|
| 17 | Natural Minor | C D D# F G G# A# |
| 18 | Major | C D E F G A B |
| 19 | Dorian | C D D# F G A A# |
| 20 | Phrygian | C C# D# F G G# A# |
| 21 | Mixolydian | C D E F G A A# |
| 22 | Melodic Minor (ascending) | C D D# F G A B |
| 23 | Harmonic Minor | C D D# F G G# B |
| 24 | Bebop Dorian | C D# E F G A A# |
| 25 | Blues | C D# F F# G A# |
| 26 | Minor Pentatonic | C D# F G A# |
| 27 | Hungarian Minor | C D D# F# G G# B |
| 28 | Ukranian Dorian (sic) | C D D# F# G A A# |
| 29 | Marva | C C# E F# G A B |
| 30 | Todi | C C# D# F# G G# B |
| 31 | Whole Tone | C D E F# G# A# |
| 32 | Chromatic | all 12 |

- Not in the list: Lydian (named in the prose of p.31 but absent from the table), Locrian, Major Pentatonic.
- Root note: press another keynote pad; default C. With Major and G, the upper rows show G A B C D E F# and the keyboard runs from G to G (p.33-34).
- Scale and root apply to both synth tracks and both MIDI tracks at once, and are saved with the Project (p.32, p.37).
- Changing either one changes notes already recorded: a new root transposes them, a new scale moves foreign notes "one semitone above or below"; it is reversible (p.34).

### Chords and arpeggio

- No chord mode and no arpeggiator: the guide describes neither, and the word "arpeggiator" does not occur in it.
- Chords are played by hand, up to six pads at once on a polyphonic Patch, or stored on a step: "you can assign up to six notes to any step in the pattern" (p.36). The factory Projects load a monophonic sound on Synth 1 and a polyphonic one on Synth 2 (p.37).
- Because pads are scale degrees, the same hand shape (every other pad) gives the triad of each degree of the scale. This follows from the layout above; the guide does not say it.

### Sequencer

- A Pattern has 16 steps, or 32 with the **Step Page** button (legend 1-16/17-32) (CT p.76).
- Real time: press **Play**, then **Record**, and play; press **Record** again to stop (p.36).
- Step editing in **Note View**: "holding down the step pad and pressing the desired note", several notes per step allowed, Record Mode not needed (CT "Inserting notes" p.41); a lit step pad shows its notes when held (p.39-40).
- Long notes: gate length in **Gate** view, and a tie-forward setting per step (CT "Tied / Drone Notes" p.52).
- Length: **Pattern Settings** view, press a step pad to set the end point, **Shift** + step pad for the start point (p.54).
- Play order: Forwards, Reverse, Ping-pong, Random (p.55-56).
- Chaining: in **Patterns** view, hold the pad of the first Pattern and press the pad of the last; they play one after the other and repeat (p.77). A progression of one chord per Pattern can be built this way.

### Transposition

- Octave buttons: move the keyboard by octaves; they do not change a recorded pattern (p.37).
- **Pattern Octave**: hold **Shift** and press an octave button to shift the whole Pattern of the selected track by octaves (p.80).
- Root note in **Scales**: the only transposition by another interval; it moves all four synth and MIDI tracks (p.34, p.37).
- Not available: transposing one track or one Pattern by semitones.

### Tempo and rhythm

- **Tempo/Swing** button opens **Tempo View**; the BPM is drawn in large digits on the grid; **Macro 1** sets it, 40 to 240 BPM, whole numbers only, 120 by default (CT "Tempo" p.86).
- Tap tempo: hold **Shift** and tap **Tempo/Swing** at least three times (p.87).
- **Click**: hold **Shift** and press **Clear**; "a metronome tick at every quarter note" whenever the sequencer plays; volume on **Macro 5** in Tempo View; switched off again at power-off (CT "Click track" p.88).
- **Swing**: **Macro 2** in Tempo View, 20 to 80, default 50; it moves the even-numbered steps (p.87).
- Sync rate, third row of **Pattern Settings** view, per track: **1/4, 1/4 T, 1/8, 1/8 T, 1/16, 1/16 T, 1/32, 1/32 T**; default 1/16, each step a 16th note (p.56-57).
- Drums: pads 1, 5, 9 and 13 of a drum track give "a simple 4/4 bass drum" (p.36): the 16-step grid is four beats of four 16th notes.
- Not available: a time signature setting (other metres only by shortening the Pattern, e.g. 12 steps), an accent on the first beat of the Click.

## What this means for gear tasks

- **Intervalles**: no machine has an interval function. Usable: the KeyStep keys themselves, **Oct -/+** for the octave, the Circuit Tracks **Chromatic** layout to count semitones, and on the KeyStep 37 **Chord** type **5th** or **Oct** with **Notes** at minimum to hear a fixed interval follow each key.
- **Gammes**: Circuit Tracks **Scales** covers major, natural, harmonic and melodic minor, three modes, minor pentatonic and blues, in any root. KeyStep 37 **Scale** covers Major, Minor, Blues and one User scale. The original KeyStep has nothing: white keys only.
- **Accords**: KeyStep 37 **Chord** types min and M (triads), m7 and M7; original KeyStep chord memory for one shape; Circuit Tracks by hand on Synth 2.
- **Tonalité et progressions**: KeyStep 37 Chord mode with a Scale on; KeyStep **Seq** with one chord per step and **Transpose**; Circuit Tracks one chord per step or per chained Pattern, and the root note to change key.
- **Rythme**: Circuit Tracks **Click**, drum steps, sync rate and **Swing**; KeyStep **Time Div**, **Swing**, **Tap** tempo and rests in a sequence, with no audible metronome.

## Not confirmed from a primary source

- Which KeyStep the learner owns. Arturia's manuals page now also lists a **KeyStep mk2** (manual 1.1.0, 2026) and a **KeyStep 37 mk2** (manual 1.1.0, 2026); neither was read, and their functions may differ.
- The eight **Time Div** values of the KeyStep. Both manuals give the count and "1/4T, 1/8T, etc."; the full list (presumably 1/4, 1/8, 1/16, 1/32 and their triplets) is only in a panel picture.
- Which physical key carries each **Scale** name on the KeyStep 37. The manual contradicts itself (minor is "Shift + C4", Major is "Key A4", the chart says keys 42 to 46); a gear task should name the silkscreened label, not the key.
- The exact notes of each KeyStep 37 **Chord** type, in particular **sus**. Only "min" on C is spelled out (C E♭ G, p.24).
- That a scale or Chord mode on the KeyStep 37 also changes the notes sent to the computer, and so what eScale hears in a quiz. The manual says everything played "will play in that scale" and treats the KeyStep as a pure MIDI source, which implies it, but does not state it for the USB output.
- The Circuit Tracks pad layout for scales of five or six notes, and the "same shape gives each triad of the scale" remark: both are deduced from the layout rules, not stated.
- Later Circuit Tracks firmware. Novation's online guide is at a later version than the Version 2 PDF read here, and its site refused automated access; functions added since (if any) are not covered.
