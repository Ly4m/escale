use gpui::{
    BoxShadow, Context, Div, FontWeight, MouseButton, MouseMoveEvent, Pixels, div, point,
    prelude::*, px,
};
use theory::{Notation, Note, Position, Tuning, fret_line};

use crate::Root;
use crate::playing::{NeckLook, Playing};
use crate::theme::{self, Theme};

pub const NECK_PANEL_HEIGHT: f32 = 300.;

const PANEL_PADDING: f32 = 12.;

const PANEL_RADIUS: f32 = 16.;

const HEADER_HEIGHT: f32 = 40.;

const FRET_NUMBERS_HEIGHT: f32 = 16.;

const NECK_AREA_HEIGHT: f32 =
    NECK_PANEL_HEIGHT - 2. * PANEL_PADDING - HEADER_HEIGHT - FRET_NUMBERS_HEIGHT;

const OPEN_ZONE_WIDTH: f32 = 56.;

const NUT_WIDTH: f32 = 6.;

const RIGHT_MARGIN: f32 = 12.;

const STRING_OVERHANG: f32 = 26.;
const OPEN_NAME_WIDTH: f32 = OPEN_ZONE_WIDTH - STRING_OVERHANG / 2.;

const LAST_FRET: u8 = 12;

const FRET_LINE_WIDTH: f32 = 2.;

const INLAY_SIZE: f32 = 12.;

const INLAY_FRETS: [u8; 4] = [3, 5, 7, 9];

const DOUBLE_INLAY_FRET: u8 = 12;

const CAPTION_SIZE: f32 = 13.;

const FRET_NUMBER_SIZE: f32 = 11.;

const OPEN_NAME_SOLFEGE_SIZE: f32 = 10.;

const OPEN_NAME_LETTERS_SIZE: f32 = 9.;

const OPEN_NAME_LINE_HEIGHT: f32 = 12.;

const CIRCLE_SIZE: f32 = 32.;

const OUTLINE_WIDTH: f32 = 3.;

const CIRCLE_SOLFEGE_SIZE: f32 = 10.;

const CIRCLE_LETTERS_SIZE: f32 = 9.;

const UKULELE_STRING_THICKNESS: f32 = 1.8;

const SWITCH_HEIGHT: f32 = 28.;

const SWITCH_PADDING: f32 = 3.;

const SWITCH_SEGMENT_WIDTH: f32 = 84.;

const SWITCH_TEXT_SIZE: f32 = 13.;

const CAPTION_GAP: f32 = 16.;

const CAPTION_PREFIX: &str = "Accordage standard : ";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellEdges {
    pub left: f32,
    pub right: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Span {
    nut_left: f32,
    fretted_start: f32,
    fretted_length: f32,
}

fn span(inner_width: f32) -> Span {
    let fretted_start = OPEN_ZONE_WIDTH + NUT_WIDTH;
    Span {
        nut_left: OPEN_ZONE_WIDTH,
        fretted_start,
        fretted_length: inner_width - fretted_start - RIGHT_MARGIN,
    }
}

fn fret_line_x(span: Span, fret: u8) -> f32 {
    span.fretted_start + span.fretted_length * fret_line(fret)
}

pub fn cell_edges_by_fret(inner_width: f32) -> Vec<CellEdges> {
    let span = span(inner_width);
    let open = CellEdges {
        left: 0.,
        right: span.fretted_start,
    };
    let fretted = (1..=LAST_FRET).map(|fret| CellEdges {
        left: fret_line_x(span, fret - 1),
        right: fret_line_x(span, fret),
    });
    std::iter::once(open).chain(fretted).collect()
}

pub fn tuning_caption(tuning: Tuning) -> String {
    let names = |notation: Notation| -> Vec<&'static str> {
        tuning
            .open_strings
            .iter()
            .rev()
            .map(|note| note.pitch_class().name(notation))
            .collect()
    };
    format!(
        "{CAPTION_PREFIX}{} · {}",
        names(Notation::Solfege).join(" "),
        names(Notation::Letters).join(" ")
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Instrument {
    #[default]
    Guitar,
    Ukulele,
}

impl Instrument {
    pub const ALL: [Instrument; 2] = [Instrument::Guitar, Instrument::Ukulele];

    pub fn tuning(self) -> Tuning {
        match self {
            Instrument::Guitar => Tuning::GUITAR,
            Instrument::Ukulele => Tuning::UKULELE,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Instrument::Guitar => "Guitare",
            Instrument::Ukulele => "Ukulélé",
        }
    }
}

fn string_thickness(instrument: Instrument, index: usize) -> f32 {
    match instrument {
        Instrument::Guitar => 1. + 0.35 * index as f32,
        Instrument::Ukulele => UKULELE_STRING_THICKNESS,
    }
}

fn row_height(tuning: Tuning) -> f32 {
    NECK_AREA_HEIGHT / tuning.open_strings.len() as f32
}

pub fn neck(
    theme: &Theme,
    panel_width: Pixels,
    playing: &Playing,
    instrument: Instrument,
    cx: &mut Context<Root>,
) -> impl IntoElement {
    let inner_width = f32::from(panel_width) - 2. * PANEL_PADDING;
    let cells = cell_edges_by_fret(inner_width);
    div()
        .w(panel_width)
        .h(px(NECK_PANEL_HEIGHT))
        .p(px(PANEL_PADDING))
        .rounded(px(PANEL_RADIUS))
        .bg(theme.panel)
        .shadow(vec![BoxShadow {
            color: theme.panel_shadow,
            offset: point(px(0.), px(8.)),
            blur_radius: px(28.),
            spread_radius: px(0.),
            inset: false,
        }])
        .flex()
        .flex_col()
        .child(header(theme, instrument, cx))
        .child(fret_numbers(theme, &cells))
        .child(neck_area(
            theme,
            instrument,
            inner_width,
            &cells,
            playing,
            cx,
        ))
}

fn header(theme: &Theme, instrument: Instrument, cx: &mut Context<Root>) -> Div {
    div()
        .h(px(HEADER_HEIGHT))
        .flex_none()
        .flex()
        .items_center()
        .gap(px(CAPTION_GAP))
        .font_family(theme::FONT_TEXT)
        .text_size(px(CAPTION_SIZE))
        .text_color(theme.text_soft)
        .child(instrument_switch(theme, instrument, cx))
        .child(tuning_caption(instrument.tuning()))
}

fn instrument_switch(theme: &Theme, selected: Instrument, cx: &mut Context<Root>) -> Div {
    let segments = Instrument::ALL.into_iter().map(|instrument| {
        let is_selected = instrument == selected;
        div()
            .id(instrument.label())
            .w(px(SWITCH_SEGMENT_WIDTH))
            .h_full()
            .flex()
            .justify_center()
            .items_center()
            .rounded_full()
            .text_size(px(SWITCH_TEXT_SIZE))
            .font_weight(FontWeight::SEMIBOLD)
            .when(is_selected, |segment| {
                segment.bg(theme.control_text).text_color(theme.menu)
            })
            .when(!is_selected, |segment| {
                segment
                    .text_color(theme.control_text)
                    .cursor_pointer()
                    .hover(|hovered| hovered.bg(theme.control_hover))
                    .on_click(cx.listener(move |root, _, _, cx| {
                        root.select_instrument(instrument, cx);
                    }))
            })
            .child(instrument.label())
    });
    div()
        .h(px(SWITCH_HEIGHT + 2. * SWITCH_PADDING))
        .flex_none()
        .flex()
        .items_center()
        .p(px(SWITCH_PADDING))
        .rounded_full()
        .bg(theme.control)
        .children(segments)
}

fn fret_numbers(theme: &Theme, cells: &[CellEdges]) -> Div {
    let numbers = cells.iter().zip(0u8..).skip(1).map(|(cell, fret)| {
        div()
            .absolute()
            .top_0()
            .left(px(cell.left))
            .w(px(cell.right - cell.left))
            .h(px(FRET_NUMBERS_HEIGHT))
            .flex()
            .justify_center()
            .items_center()
            .child(fret.to_string())
    });
    div()
        .relative()
        .h(px(FRET_NUMBERS_HEIGHT))
        .flex_none()
        .font_family(theme::FONT_TEXT)
        .text_size(px(FRET_NUMBER_SIZE))
        .text_color(theme.text_soft)
        .children(numbers)
}

fn neck_area(
    theme: &Theme,
    instrument: Instrument,
    inner_width: f32,
    cells: &[CellEdges],
    playing: &Playing,
    cx: &mut Context<Root>,
) -> Div {
    let tuning = instrument.tuning();
    let span = span(inner_width);
    let neck_end = fret_line_x(span, LAST_FRET);
    let string_count = tuning.open_strings.len();
    let row_height = row_height(tuning);
    let row_centre = |string: usize| row_height * (string as f32 + 0.5);

    // No z-index in GPUI: later siblings paint on top, so the order below is
    // the paint order.
    let wood = div()
        .absolute()
        .top_0()
        .left(px(span.nut_left))
        .w(px(neck_end - span.nut_left))
        .h(px(NECK_AREA_HEIGHT))
        .bg(theme.neck_wood);

    let inlay = |cell: &CellEdges, centre_y: f32| {
        let middle = (cell.left + cell.right) / 2.;
        div()
            .absolute()
            .top(px(centre_y - INLAY_SIZE / 2.))
            .left(px(middle - INLAY_SIZE / 2.))
            .size(px(INLAY_SIZE))
            .rounded_full()
            .bg(theme.neck_inlay)
    };
    let middle_y = NECK_AREA_HEIGHT / 2.;
    let double_offset = NECK_AREA_HEIGHT / 6.;
    let inlays: Vec<Div> = INLAY_FRETS
        .iter()
        .map(|&fret| inlay(&cells[usize::from(fret)], middle_y))
        .chain([
            inlay(
                &cells[usize::from(DOUBLE_INLAY_FRET)],
                middle_y - double_offset,
            ),
            inlay(
                &cells[usize::from(DOUBLE_INLAY_FRET)],
                middle_y + double_offset,
            ),
        ])
        .collect();

    let frets = (1..=LAST_FRET).map(|fret| {
        div()
            .absolute()
            .top_0()
            .left(px(fret_line_x(span, fret) - FRET_LINE_WIDTH / 2.))
            .w(px(FRET_LINE_WIDTH))
            .h(px(NECK_AREA_HEIGHT))
            .bg(theme.neck_fret)
    });

    let nut = div()
        .absolute()
        .top_0()
        .left(px(span.nut_left))
        .w(px(NUT_WIDTH))
        .h(px(NECK_AREA_HEIGHT))
        .bg(theme.neck_nut);

    let strings = (0..string_count).map(|string| {
        let thickness = string_thickness(instrument, string);
        let left = OPEN_ZONE_WIDTH - STRING_OVERHANG;
        div()
            .absolute()
            .top(px(row_centre(string) - thickness / 2.))
            .left(px(left))
            .w(px(neck_end - left))
            .h(px(thickness))
            .bg(theme.neck_string)
    });

    let positions: Vec<Div> = (0..string_count)
        .flat_map(|string| {
            cells
                .iter()
                .zip(0u8..)
                .map(move |(cell, fret)| (string, fret, *cell))
        })
        .map(|(string, fret, cell)| {
            let note = tuning.note_at(Position { string, fret });
            let look = playing.neck_look(note);
            position_cell(theme, note, look, fret, cell, row_height, cx)
                .top(px(row_height * string as f32))
        })
        .collect();

    div()
        .relative()
        .h(px(NECK_AREA_HEIGHT))
        .flex_none()
        .child(wood)
        .children(inlays)
        .children(frets)
        .child(nut)
        .children(strings)
        .children(positions)
}

fn position_cell(
    theme: &Theme,
    note: Note,
    look: NeckLook,
    fret: u8,
    cell: CellEdges,
    row_height: f32,
    cx: &mut Context<Root>,
) -> Div {
    let target = div()
        .absolute()
        .left(px(cell.left))
        .w(px(cell.right - cell.left))
        .h(px(row_height))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |root, _, _, cx| root.mouse_pressed(note, cx)),
        )
        .on_mouse_move(cx.listener(move |root, event: &MouseMoveEvent, _, cx| {
            root.mouse_moved_over_key(event, note, cx);
        }));
    let content = match (look, fret) {
        (NeckLook::Resting, 0) => Some(open_string_name(theme, note, row_height)),
        (NeckLook::Resting, _) => None,
        (lit, _) => Some(lit_circle(note, lit, row_height, fret == 0, cell)),
    };
    target.children(content)
}

fn open_string_name(theme: &Theme, note: Note, row_height: f32) -> Div {
    let name = |notation: Notation| note.pitch_class().name(notation);
    div()
        .absolute()
        .top_0()
        .left_0()
        .w(px(OPEN_NAME_WIDTH))
        .h(px(row_height))
        .flex()
        .flex_col()
        .justify_center()
        .items_center()
        .font_family(theme::FONT_TEXT)
        .line_height(px(OPEN_NAME_LINE_HEIGHT))
        .text_color(theme.text_soft)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(OPEN_NAME_SOLFEGE_SIZE))
                .child(name(Notation::Solfege)),
        )
        .child(
            div()
                .text_size(px(OPEN_NAME_LETTERS_SIZE))
                .child(name(Notation::Letters)),
        )
}

fn lit_circle(note: Note, look: NeckLook, row_height: f32, open: bool, cell: CellEdges) -> Div {
    let pitch_class = note.pitch_class();
    let fill = if look == NeckLook::ExactHeld {
        theme::held_note_colour(pitch_class)
    } else {
        theme::note_colour(pitch_class)
    };
    let outlined = matches!(look, NeckLook::Exact | NeckLook::ExactHeld);
    let centre_x = if open {
        OPEN_NAME_WIDTH / 2.
    } else {
        (cell.right - cell.left) / 2.
    };
    div()
        .absolute()
        .top(px((row_height - CIRCLE_SIZE) / 2.))
        .left(px(centre_x - CIRCLE_SIZE / 2.))
        .size(px(CIRCLE_SIZE))
        .rounded_full()
        .bg(fill)
        .when(outlined, |circle| {
            circle.border(px(OUTLINE_WIDTH)).border_color(theme::INK)
        })
        .flex()
        .flex_col()
        .justify_center()
        .items_center()
        .font_family(theme::FONT_TEXT)
        .line_height(px(OPEN_NAME_LINE_HEIGHT))
        .text_color(theme::INK)
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(CIRCLE_SOLFEGE_SIZE))
                .child(pitch_class.name(Notation::Solfege)),
        )
        .child(
            div()
                .text_size(px(CIRCLE_LETTERS_SIZE))
                .child(pitch_class.name(Notation::Letters)),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINIMUM_PANEL_INNER_WIDTH: f32 = 900. - 2. * 16. - 2. * PANEL_PADDING;

    #[test]
    fn the_guitar_caption_lists_the_strings_from_the_lowest() {
        assert_eq!(
            tuning_caption(Tuning::GUITAR),
            "Accordage standard : Mi La Ré Sol Si Mi · E A D G B E"
        );
    }

    #[test]
    fn the_ukulele_caption_keeps_its_re_entrant_order() {
        assert_eq!(
            tuning_caption(Tuning::UKULELE),
            "Accordage standard : Sol Do Mi La · G C E A"
        );
    }

    #[test]
    fn the_guitar_uses_the_guitar_tuning_and_its_label() {
        assert_eq!(Instrument::Guitar.tuning(), Tuning::GUITAR);
        assert_eq!(Instrument::Guitar.label(), "Guitare");
    }

    #[test]
    fn the_ukulele_uses_the_ukulele_tuning_and_its_label() {
        assert_eq!(Instrument::Ukulele.tuning(), Tuning::UKULELE);
        assert_eq!(Instrument::Ukulele.label(), "Ukulélé");
    }

    #[test]
    fn the_ukulele_neck_spreads_four_strings_over_the_same_area() {
        let row = |instrument: Instrument| row_height(instrument.tuning());
        assert!((row(Instrument::Guitar) - 36.).abs() < 2.);
        assert!((row(Instrument::Ukulele) - 54.).abs() < 2.);
        assert!((row(Instrument::Ukulele) * 4. - NECK_AREA_HEIGHT).abs() < 1e-3);
    }

    #[test]
    fn ukulele_strings_all_have_the_same_thickness() {
        for string in 0..4 {
            assert_eq!(
                string_thickness(Instrument::Ukulele, string),
                UKULELE_STRING_THICKNESS
            );
        }
        assert_eq!(UKULELE_STRING_THICKNESS, 1.8);
    }

    #[test]
    fn there_is_one_cell_for_the_open_zone_and_one_per_fret() {
        assert_eq!(cell_edges_by_fret(800.).len(), 13);
    }

    #[test]
    fn the_open_cell_ends_at_the_nut() {
        let cells = cell_edges_by_fret(800.);
        assert_eq!(cells[0].left, 0.);
        assert_eq!(cells[0].right, OPEN_ZONE_WIDTH + NUT_WIDTH);
    }

    #[test]
    fn each_cell_ends_at_its_fret_line() {
        let inner_width = 800.;
        let span = span(inner_width);
        for (fret, cell) in cell_edges_by_fret(inner_width).iter().enumerate().skip(1) {
            let line = span.fretted_start + span.fretted_length * fret_line(fret as u8);
            assert!((cell.right - line).abs() < 1e-3, "fret {fret}");
        }
    }

    #[test]
    fn cells_touch_without_overlapping() {
        let cells = cell_edges_by_fret(800.);
        for pair in cells.windows(2) {
            assert_eq!(pair[0].right, pair[1].left);
        }
    }

    #[test]
    fn the_last_cell_ends_at_the_end_of_the_neck() {
        let inner_width = 800.;
        let cells = cell_edges_by_fret(inner_width);
        assert!((cells[12].right - (inner_width - RIGHT_MARGIN)).abs() < 1e-3);
    }

    #[test]
    fn at_the_minimum_window_width_the_fret_12_cell_is_about_46_px() {
        let cell = cell_edges_by_fret(MINIMUM_PANEL_INNER_WIDTH)[12];
        assert!((cell.right - cell.left - 46.).abs() < 1., "{cell:?}");
    }

    #[test]
    fn strings_get_thicker_towards_the_bottom() {
        assert_eq!(string_thickness(Instrument::Guitar, 0), 1.);
        assert!((string_thickness(Instrument::Guitar, 5) - 2.75).abs() < 1e-6);
    }
}
