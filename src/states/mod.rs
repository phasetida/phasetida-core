pub mod block_area;
pub mod effect;
pub mod initializing;
pub mod input;
pub mod judge;
pub mod lines;
pub mod statistics;

use std::ops::{Deref, DerefMut};

use serde::Serialize;

use crate::{
    LINE_STATES, WORLD_RECT,
    chart::{self},
};

#[derive(Default)]
pub struct LineData {
    pub line_state: LineState,
    pub notes_above_state: Vec<NoteState>,
    pub notes_below_state: Vec<NoteState>,
    pub speed_events: Vec<chart::Event1>,
    pub move_events: Vec<chart::Event4>,
    pub rotate_events: Vec<chart::Event2>,
    pub alpha_events: Vec<chart::Event2>,
}

#[derive(Debug, Clone, Copy)]
pub struct LineState {
    pub enable: bool,
    pub x: f64,
    pub y: f64,
    pub rotate: f64,
    pub alpha: f64,
    pub speed: f64,
    pub line_y: f64,
    pub tick_time: f64,
    pub event_speed_index_cache: i64,
    pub event_move_index_cache: i64,
    pub event_rotate_index_cache: i64,
    pub event_alpha_index_cache: i64,
    pub bpm: f64,
}

impl Default for LineState {
    fn default() -> Self {
        Self {
            enable: false,
            x: 0.0,
            y: 0.0,
            rotate: 0.0,
            alpha: 0.0,
            speed: 1.0,
            line_y: 0.0,
            tick_time: 0.0,
            event_speed_index_cache: 0,
            event_move_index_cache: 0,
            event_rotate_index_cache: 0,
            event_alpha_index_cache: 0,
            bpm: 0.0,
        }
    }
}

impl Deref for LineData {
    type Target = LineState;

    fn deref(&self) -> &Self::Target {
        &self.line_state
    }
}

impl DerefMut for LineData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.line_state
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NoteScore {
    Perfect,
    Good,
    Bad,
    Miss,
    None,
}

pub struct NoteState {
    pub note: chart::Note,
    pub highlight: bool,
    pub score: NoteScore,
    pub hold_cool_down: f64,
    pub extra_score: NoteScore,
}

/// Metadata of the level
#[derive(Serialize)]
pub struct Metadata {
    /// The estimated length of the chart
    pub length_in_second: f64,

    /// The offset of the chart
    pub offset: f64,

    /// The format version of the chart
    pub format_version: i32,

    /// The count of lines
    pub lines: u32,

    /// The count of block areas
    pub block_areas: u32,
}

impl Default for NoteState {
    fn default() -> Self {
        Self {
            highlight: false,
            score: NoteScore::None,
            hold_cool_down: 0.0,
            extra_score: NoteScore::None,
            note: chart::Note {
                r#type: chart::NoteType::Tap,
                time: 0,
                position_x: 0.0,
                hold_time: 0.25,
                speed: 0.0,
                floor_position: 0.0,
            },
        }
    }
}

pub fn get_seconds_per_tick(bpm: f64) -> f64 {
    60.0 / bpm / 32.0
}

/// Reset the state of notes that before the `before_time_in_second` to PERFECT
pub fn reset_note_state(before_time_in_second: f64) {
    LINE_STATES.with_borrow_mut(|state| {
        for line in state.iter_mut() {
            let seconds_per_tick = get_seconds_per_tick(line.bpm);
            let process_notes = |notes: &mut [NoteState]| {
                for note in notes.iter_mut() {
                    note.hold_cool_down = 0.0;
                    let note_time_in_second = f64::from(note.note.time) * seconds_per_tick;
                    let hold_time_in_second =
                        (f64::from(note.note.time) + note.note.hold_time) * seconds_per_tick;
                    if note_time_in_second >= before_time_in_second {
                        note.extra_score = NoteScore::None;
                        note.score = NoteScore::None;
                    } else if hold_time_in_second >= before_time_in_second {
                        note.score = NoteScore::None;
                    } else {
                        note.score = NoteScore::Perfect;
                        note.extra_score = NoteScore::Perfect;
                    }
                }
            };
            process_notes(&mut line.notes_above_state);
            process_notes(&mut line.notes_below_state);
        }
    });
    statistics::refresh_chart_statistics();
}

/// Ticking all states, including lines, judges and chart statistics
pub fn tick_all(
    time_in_second: f64,
    delta_time_in_second: f64,
    auto: bool,
    judge_ignore_block_area: bool,
) {
    WORLD_RECT.with_borrow(|world_rect| {
        lines::tick_lines(time_in_second, world_rect);
        effect::tick_effect(delta_time_in_second);
        block_area::tick_block_areas(time_in_second);
        input::tick_touches_in_block_area(judge_ignore_block_area);
        if judge::tick_lines_judge(delta_time_in_second, auto, world_rect) {
            statistics::refresh_chart_statistics();
        }
    });
}
