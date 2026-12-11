# What the learner's gear can do

Research for [issue #26](https://github.com/Ly4m/escale/issues/26), part of the map in [issue #16](https://github.com/Ly4m/escale/issues/16).

Question: what do the Arturia KeyStep and the Novation Circuit Tracks offer that gear tasks can use for intervals, scales, chords, progressions and rhythm, and what are these functions called on each machine?

Function names are given **in bold exactly as the manual prints them**; the panels of both machines are labelled in English, so a French gear task should quote the English label.

## Sources

All four are manufacturer manuals, read in full for the sections cited.

| Short name | Document | Where |
|---|---|---|
| **KS37** | Arturia, *User Manual KeyStep 37*, product version 1.0, revision date 17 December 2020 (file `keystep-37_Manual_1_1_EN.pdf`) | <https://www.arturia.com/api/download/products/keystep-37/manual/keystep-37_Manual_1_1_EN.pdf> |
| **KS37mk2** | Arturia, *User Manual KeyStep 37 mk2*, product version 1.0, revision date 27 July 2026 (file `keystep-37-mk2_Manual_1_1_0_EN.pdf`), read in full | <https://www.arturia.com/api/download/products/keystep-37-mk2/manual/keystep-37-mk2_Manual_1_1_0_EN.pdf> |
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

**The learner owns a KeyStep 37 mk2**, which is a different machine from the "KeyStep 37" column of this table: see [its own section](#arturia-keystep-37-mk2-the-learners-keyboard) (15 scales, 13 chord presets, 16 arp modes, 64 patterns, other buttons).

Neither KeyStep makes any sound of its own: it is a controller, heard only through what it is plugged into (KS37 p.4-7, "USB MIDI keyboard controller"). The Circuit Tracks has its own synths and drums.

## Arturia KeyStep 37 (first model, not the learner's)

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

## Arturia KeyStep 37 mk2 (the learner's keyboard)

Research for [issue #27](https://github.com/Ly4m/escale/issues/27). The learner owns this model, not the first KeyStep 37 described above. Everything in this section is about the **mk2** and comes from the **KS37mk2** manual; "first 37" means the section above. The mk2 is a different panel: it has a display with menus, an **Encoder** and a **Back** button, and no **Seq / Arp** toggle, no **Rate** knob, no **Tap** button and no **Type / Notes / Vel>Notes / Strum** chord knobs. Gear tasks written for the first 37 do not carry over as they are.

Like the first 37 it makes no sound of its own: "a full-featured USB MIDI keyboard controller" (KS37mk2, front matter, "Thank you for purchasing").

### Summary: what differs from the first KeyStep 37

| Function | mk2: printed name and access | Differs from the first 37? |
|---|---|---|
| Scale | **Scale**, blue label under the **Chord** button: **Shift** + **Chord** opens the menu (**Global Scale**, **Global Root**, **Pattern Scale**, **Root**). 15 scales and **User**. Shortcut keys **Scale: Off, Major, Minor, Blues, User** | Yes: 15 named scales instead of 3, root set in a menu instead of on the keys, an **Off** key instead of **Chrom**, a scale per pattern |
| Chord mode | **Chord** button; long-press for the **Chord/Preset** menu: User, Octave, 5th, Major Triad, Minor Triad, Sus 2, Sus 4, Major 7, Minor 7, Major 9, Minor 9, Major 11, Minor 11 | Yes: a button and a menu instead of **Shift** + **Hold** and four knobs; **Sus 2** and **Sus 4** instead of one "sus"; **Spread**, **Strum Type** and **Voicing** are new |
| Arpeggiator | **Arp** button; **Shift** + a key under **Seq Pattern / Arp Mode** 1 to 16 | Yes: 16 modes instead of 8; Inclusive, Exclusive, Walk and Pattern are gone |
| Sequencer | **Seq** button; 4 banks of 16 patterns, 64 steps, 8 notes per step | Yes: 64 patterns instead of 8; rest and tie on **Hold** instead of **Tap**; patterns must be saved; chaining |
| Tempo | **Tempo** button (drawn as a metronome): tap once then turn the Encoder, tap 3 times, or long-press for the menu | Yes: no **Rate** knob, no **Tap** button. Range not printed |
| Time division | **Rate: < Time Div >** keys: 1/2, 1/4, 1/8, 1/16, 1/32; a sub-division key for straight, triplet (T), dotted (D) | Yes: a 1/2 value and dotted values are new; the list is printed |
| Metronome | An on-screen metronome that blinks every quarter note, and a visual count-in. No audible click is described | Partly: the visual pulse moved from the **Tap** button to the display; the count-in is new; still no sound |
| Transpose | **Oct -** / **Oct +**, 3 octaves either way; a playing sequence is transposed by pressing a key; **< Octave >** keys shift a pattern by octaves | Yes: range 3 instead of 4; the **Transpose** and **Kbd Play** labels of the first 37 are not in the mk2 manual |
| Swing, Gate | **Swing** 50 to 75 % in the Tempo menu; **Gate** 10 to 90 % with **Shift** + the Pitch strip | Yes for access (were **Shift** + key); Swing is a range instead of nine steps |

### Scales: **Scale**

- What it does: "Scale works by simply redirecting those notes that don't belong to the scale you have selected" (KS37mk2 §1.1.2 p.6). Same principle as the first 37: a filter, not a display.
- How to reach it: "Holding Shift and pressing the Chord/Scale button" (§1.1.2 p.6). The button is printed **Chord** with **Scale** in blue underneath (pictures p.5, p.6). The same settings are under the Encoder's Global Settings, which lists "Scale" (§1.1.4 p.9; §7.6.1 p.74: "Scale: Global Scale and Global Root").
- **Global Scale** "will affect everything you play on the keyboard, all Sequencer Patterns, and the Arpeggiator" (§1.1.2.1 p.6). First choice **Off**: "the keyboard is in normal, chromatic mode... the Chord/Scale button is unlit. Selecting any other Scale will turn on a blue light in the Chord/Scale button."
- The list under **Type**, as printed (§1.1.2.1 p.6): **Major**, **Minor** (natural minor), **Dorian**, **Phrygian**, **Lydian**, **Mixolydian**, **Locrian**, **Harmonic Minor**, **Blues** ("with only 6 notes"), **Pentatonic Major**, **Pentatonic Minor**, **Japanese**, **Gypsy**, **Arabic** ("Arabic or double harmonic scale"), **Freygish** ("Freygish or Phrygian dominant scale"), **User**. The first 37 had Major, Minor, Blues and User only.
- Not in the list: melodic minor, whole tone. There is no "Chromatic" entry; chromatic is **Off** (p.7).
- **Global Root**: a menu entry, shown as "Scale/Global Root F#" on the display (§1.1.2.3 p.7). On the first 37 the root was set with Shift + Scale key + a key of the lowest octave; the mk2 manual describes only the menu.
- Shortcut: the keyboard carries a **Scale** group of blue labels over its top keys: **Off, Major, Minor, Blues, User** (pictures p.7 and p.23). "You can activate different scales quickly by holding Shift and pressing one of the top four keys on the Keyboard, or turn off Scale mode by holding Shift and press the highest G#" (§1.1.2.2 p.7). The other eleven named scales are reached through the menu only.
- **Pattern Scale** and **Root**: a scale and a root for one Sequencer Pattern (§1.1.2.4 p.7, §1.1.2.6 p.8). This differs from the first 37, where the scale was not stored in a sequence.
- **User** scale: "The last Scale in the Pattern Scale list"; when the display says **User (Keys to edit)**, play the keys to include (§1.1.2.5 p.8). The manual adds "User Scale is only available in Sequencer Pattern mode" (p.7), which sits oddly with the **User** shortcut key; it does not explain.
- Feedback, new on the mk2: "notes that are within the selected Scale light up white and corrected (transposed) notes light up in green" on the LEDs above the keys (§1.1.2 p.6). Holding **Shift** shows on those LEDs whether a scale is on (§1.1.10.1 p.15).
- The manual does not print the notes of any scale, and does not say to which neighbour a foreign note is moved.

### Chords: **Chord** mode

- "You can then play an entire chord by pressing a single key on the keyboard. The chord will transpose automatically as you play different notes" (KS37mk2 §4 p.53).
- On: "just press the Chord button and play any key. You will hear a default major Chord" (§4 p.53). On the first 37 it was Shift + Hold.
- Presets: "Long-pressing the Chord button takes you to the Preset menu" (display: **Chord/Preset**). The list as printed (§4.1 p.53): **User, Octave, 5th, Major Triad, Minor Triad, Sus 2, Sus 4, Major 7, Minor 7, Major 9, Minor 9, Major 11, Minor 11**. The display abbreviates (the example screen reads "min7").
- Compared with the first 37 (USr, Oct, 5th, sus, min, m7, m9, m11, M, M7, M9, M11): the same set, except that "sus" is now two entries, **Sus 2** and **Sus 4**.
- Still not available as presets: diminished, augmented, dominant 7th, 6th chords.
- **The notes of each chord type are not printed anywhere in the manual.** The names are the only information. What the learner can do instead: "The LEDs above the keyboard indicate the root note in white and the added Chord notes in blue" (§4.1.1 p.53), also when holding **Shift** in Chord mode (§1.1.10.1 p.15).
- User chord: hold **Chord**, play notes, release; "The first note you entered will become the root of the Chord"; 16 notes at most; "not saved when KeyStep 37 mk2 is powered down, but it is saved when used in a Sequencer Pattern" (§4.1.2 p.54).
- Other entries of the long-press menu: **Spread** (No, Velocity, Aftertouch, or 1 to 16 notes; §4.1.3 p.54), **Strum (ms)** 0 to 500, **Strum (sync)** Off or 1/64 to 1/4, **Strum Type** (Up, Alt Up, Down, Alt Down), **Voicing** (§4.1.4-4.1.7 p.55).
- **Voicing** matters for gear tasks: with it on, the keyboard "voices the chords differently... When playing C Maj followed by F Maj, the whole chord doesn't just move a fourth up but is re-voiced"; settings "Bass 1–3 add a bass note 1, 2, or 3 octaves down" (§4.1.7 p.55). So with Voicing on the chord is not guaranteed to be in root position. The manual names On and Bass 1 to 3 but does not list the settings in full, nor the default.
- In Chord mode the four knobs "let you edit chord Type, Spread, Strumming and Voicing" (§1.1.9.3 p.14).
- Chord with Scale: **the mk2 manual does not say whether the generated chord notes follow the scale.** The first 37 manual said so outright; this one only says the Global Scale affects "everything you play on the keyboard".
- Chord with the sequencer: each chord note is recorded as its own note, 8 per step at most (§2.3.7 p.32, §4.2.1 p.56).

### Arpeggiator: **Arp**

- "Turn on the Arpeggiator by pressing the Arpeggiator button; Hold Shift and select an Arpeggio Mode (use the keyboard keys under **Arp Mode**); Hold down some keys" (KS37mk2 §3.2.1 p.42). The button is printed **Arp**; the key group is printed **Seq Pattern / Arp Mode**, numbered 1 to 16 (panel picture p.4). In Arp mode knob 1 also selects the type (§1.1.9.3 p.14).
- 16 modes (§3.3 p.47-49): 1 **Up**, 2 **Down**, 3 **UpDown**, 4 **Random**, 5 **Order** ("in the order you played them"), 6 **Poly** ("All notes held will play as a repeating chord"), 7 **Short 1**, 8 **Short 2**, 9 **Long 1**, 10 **Long 2**, 11 **Long 3**, 12 **Poly 1**, 13 **Poly 2**, 14 **Poly 3**, 15 **Poly 4** (7 to 15 are "generative" rhythmic patterns), 16 **User Sequence** (the last played Sequencer Pattern, played by the arpeggiator with the notes held).
- Compared with the first 37 (Up, Down, Inclusive, Exclusive, Random, Walk, Pattern, Order): Up, Down, Random and Order remain; Inclusive and Exclusive are replaced by a single **UpDown**, and the manual does not say whether it repeats the end notes; Walk and Pattern are gone.
- Range: **Shift** + one of the 4 lowest keys, group printed **Seq Bank / Arp Octave** 1 to 4 (§3.2.5 p.44). First 37: Shift + Oct buttons.
- **Hold** keeps it running; up to 64 notes (§1.1.11 p.16; first 37: 32).
- With Chord mode on, "Notes from the Chord are added to the Arpeggio": one key gives the arpeggiated chord (§3.2.10 p.46, §4.2.2 p.56).
- Also new: **Arp** long-press for **Arpeggiator Length** (1 to 64 steps) and **Arpeggio Retrigger** (§3.3.3.2, §3.3.4 p.50); **To Seq** (Shift + **Arp**) turns the arpeggio into a pattern (§3.2.7 p.45); **Mutate** and **Spice** add random changes (§3.2.8-3.2.9 p.45-46).

### Sequencer: **Seq**

- "4 banks of 16 Sequencer Patterns, making a total of 64... Each Pattern can be 64 steps long with up to 8 notes per step" (KS37mk2 §1.1.1 p.5, §2 p.21). First 37: 8 sequences.
- Select: **Seq** button lit, then **Shift** + one of the lowest four keys (bank, **Seq Bank** 1 to 4) and **Shift** + one of the next 16 keys (**Seq Pattern** 1 to 16) (§2.2.2 p.23).
- Step recording: **Seq** lit, press **Record**, play one or more keys, lift all fingers to advance, **Stop** to finish; this erases the pattern unless Overdub is on (§2.3.1 p.25).
- Rest: press **Hold** while recording. Tie: keep the keys down and press **Hold** (§2.3.1.3-2.3.1.4 p.26). On the first 37 both were on the **Tap** button.
- Real time: **Record** then **Play**; notes are quantised to the nearest step; it cannot lengthen a pattern (§2.3.2-2.3.3 p.28). **Overdub**: Shift + **Record** (§2.3.11 p.33).
- Length: **Shift** + the Tempo button, whose blue label is **Length**; Encoder, 1 to 64 steps; default 16 (§2.3 p.24, §2.3.6 p.31). First 37: Record + a key.
- Save: "Hold Shift and Sequencer/Save, then select the location by turning the Encoder" (p.24). The first 37 section above records no such step.
- **Chain**: Shift + **Play** (blue label **Chain**), then pick patterns; the chain is lost at power-off (§2.3.12 p.34). One chord per pattern, or one chord per step, gives a looped progression.
- **Seq Edit** keys with Shift: **< Nudge >**, **< Octave >**, **Double**, **Quant**, **Reload**, **Clear**, **Undo** (§2.2.1 p.23, §2.3.14-2.3.21 p.36-37; labels on the panel picture p.4).
- Stored per pattern: Scale and Root, Tempo, Gate, Swing, Time Division, chord settings (§7.4.1-7.4.2 p.71-72).

### Transposition

- **Oct -** / **Oct +** "transposes the keyboard by as much as 3 octaves up or down"; both together reset (KS37mk2 §1.1.12 p.16). First 37: 4 octaves.
- A playing sequence follows the keys: the sequencer "lets you transpose the sequence by playing a key on the keyboard" (§2.1 p.21); "play any key to hear the Pattern transposed" (§2.3.1 p.25).
- **< Octave >** keys under **Seq Edit**, with Shift: move a pattern by octaves (§2.3.15 p.36).
- **Global Root** and pattern **Root**: move a scale to another key (above).
- The words "Transpose mode" do not occur. "Keyboard Play" occurs only in two headings and in the **Keyboard Play Channel** MIDI setting (§2.2.0.1-2.2.0.2 p.22); **the manual does not say how to switch between keys that transpose the sequence and keys that play over it** (on the first 37: Shift + Oct - and Shift + Oct +).

### Tempo and rhythm

- **Tempo** button, "illustrated by a metronome" (§1.1.3 p.8): tap once and turn the Encoder within one second; or tap at least 3 times for tap tempo; or long-press for the Tempo menu (§2.2.3 p.24, §2.3.13 p.34). Default 120 BPM; the display shows one decimal ("Tempo: 120.0 BPM", p.24).
- **The BPM range is not printed** (first 37: 30 to 240).
- **Time Division**, printed **Rate: < Time Div >** on the keys: with Shift, "The left arrow halves the Time Division from 1/16 to 1/8 to 1/4 to 1/2. The right arrow doubles the Time Division from 1/16 to 1/32" (§2.3.13.1 p.35). So five values: 1/2, 1/4, 1/8, 1/16, 1/32; default 1/16.
- **Sub Division**: Shift + "the key with the 8th note symbol (under Rate)" cycles straight, triplet (1/4T), dotted (1/4D) (§2.3.13.2 p.35). The Tempo long-press menu (**Timing**) offers "any Time and Sub Division ranging from 1/2D to 1/32T". The first 37 had eight values, with triplets, and its manual names neither a 1/2 nor a dotted value.
- **Swing**: long-press **Tempo**, scroll to **Swing** (display "Timing/Swing"); 50 to 75 %; 67 % is the jazz triplet feel (§2.3.9 p.33).
- **Gate**: Shift + the Pitch strip, 10 % to 90 % (§2.3.1.6 p.28). **Spice**: Shift + the Mod strip, random gate length and ratchets (§1.1.13.4 p.18).
- Metronome: "The on-screen Metronome shows the current BPM rate. It blinks once for every 1/4 note, regardless of the Time Division selected" (§2.3.5.3 p.31). **Recording Count-In**, in the **Seq** long-press settings, is "a visual count-in before recording starts" (§2.5.5 p.39). **No audible click is described**, and the manual still advises slaving a drum machine to "be sure where the downbeat is" (§2.3.2 p.28).
- Not described: time signatures, accents.

### Do Scale and Chord mode change what the computer receives?

**The manual does not answer this in so many words.** No sentence says that the notes sent on USB are the corrected ones, and none says they are the raw keys. What it does say:

- Scale "works by simply redirecting those notes that don't belong to the scale" and affects "everything you play on the keyboard" (§1.1.2 p.6).
- The keyboard has no sound engine; all it produces is USB, MIDI and CV output. "Only data created on the KeyStep 37 mk2 (like notes or clock) is passed on to MIDI Out and the CV Outputs" (§1.1.5.2 p.10), and the knobs send "via MIDI/USB Out" (§1.1.9.1 p.13).
- The sequencer records "each note of a Chord from Chord mode... as an independent note" (§2.3.7 p.32).
- No setting is described that would send raw key numbers while Scale or Chord is on (no "local" or bypass option in the MIDI menu, §1.1.5.1 p.9).

Reading these together, the redirected notes and the added chord notes can only exist as outgoing notes, so eScale should expect to receive them; but that is a deduction, to be checked once with the keyboard plugged in. For a quiz answered on the keyboard, the safe state is the one the manual does describe: **Scale Off** (Shift + the **Off** key, blue light of the **Chord** button out) and Chord mode off. The mk2 gives two visible warnings the first 37 did not: the blue light in the **Chord** button, and green LEDs over corrected notes.

### What the mk2 manual does not say

- The notes of each scale and of each chord preset.
- The BPM range.
- Whether chords generated by Chord mode are corrected by the active Scale.
- Whether Scale or Chord mode changes the notes sent over USB MIDI specifically (see above).
- How to choose between transposing a running sequence and playing over it.
- Whether **UpDown** repeats the top and bottom notes.
- The full list and default of the **Voicing** setting.
- How the Chord button shows that Chord mode is on, as distinct from its blue Scale light.
- Why the shortcut row has a **User** key when the User scale is "only available in Sequencer Pattern mode". The text says "top four keys" where the picture shows five labels, and one sentence lists the shortcut scales as "Major, Major, Blues, or User" (§1.1.10.1 p.15).
- The manual is thin and partly inherited from the older one (a "© 2019" line, the old "Chord memory" wording); the firmware may do more than it describes.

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

The KeyStep lines below were written for the first KeyStep 37. On the learner's **mk2**: **Scale** also covers the seven modes, harmonic minor and both pentatonics in any root; **Chord** presets are Major Triad, Minor Triad, Sus 2, Sus 4 and the 7th, 9th and 11th chords, with the added notes shown on the LEDs; rests are entered with **Hold**; the metronome is on the display only; and Scale and Chord must be off for a quiz answered on the keys.

- **Intervalles**: no machine has an interval function. Usable: the KeyStep keys themselves, **Oct -/+** for the octave, the Circuit Tracks **Chromatic** layout to count semitones, and on the KeyStep 37 **Chord** type **5th** or **Oct** with **Notes** at minimum to hear a fixed interval follow each key.
- **Gammes**: Circuit Tracks **Scales** covers major, natural, harmonic and melodic minor, three modes, minor pentatonic and blues, in any root. KeyStep 37 **Scale** covers Major, Minor, Blues and one User scale. The original KeyStep has nothing: white keys only.
- **Accords**: KeyStep 37 **Chord** types min and M (triads), m7 and M7; original KeyStep chord memory for one shape; Circuit Tracks by hand on Synth 2.
- **Tonalité et progressions**: KeyStep 37 Chord mode with a Scale on; KeyStep **Seq** with one chord per step and **Transpose**; Circuit Tracks one chord per step or per chained Pattern, and the root note to change key.
- **Rythme**: Circuit Tracks **Click**, drum steps, sync rate and **Swing**; KeyStep **Time Div**, **Swing**, **Tap** tempo and rests in a sequence, with no audible metronome.

## Not confirmed from a primary source

- The learner owns a **KeyStep 37 mk2**; its manual has since been read (section above, with its own list of what that manual does not say). The 32-key **KeyStep mk2** manual was not read.
- The eight **Time Div** values of the KeyStep. Both manuals give the count and "1/4T, 1/8T, etc."; the full list (presumably 1/4, 1/8, 1/16, 1/32 and their triplets) is only in a panel picture.
- Which physical key carries each **Scale** name on the KeyStep 37. The manual contradicts itself (minor is "Shift + C4", Major is "Key A4", the chart says keys 42 to 46); a gear task should name the silkscreened label, not the key.
- The exact notes of each KeyStep 37 **Chord** type, in particular **sus**. Only "min" on C is spelled out (C E♭ G, p.24).
- That a scale or Chord mode on the KeyStep 37 (either model) also changes the notes sent to the computer, and so what eScale hears in a quiz. The manual says everything played "will play in that scale" and treats the KeyStep as a pure MIDI source, which implies it, but does not state it for the USB output.
- The Circuit Tracks pad layout for scales of five or six notes, and the "same shape gives each triad of the scale" remark: both are deduced from the layout rules, not stated.
- Later Circuit Tracks firmware. Novation's online guide is at a later version than the Version 2 PDF read here, and its site refused automated access; functions added since (if any) are not covered.
