use serde::Deserialize;

use crate::math;

/// The raw chart format
#[derive(Clone)]
pub enum ChartRaw {
    /// The old format of chart
    V1(ChartV1),

    /// The new(standard) format of chart
    V3(Chart),
}

/// The standard(v3) format of chart
#[derive(Deserialize, Clone)]
pub struct Chart {
    /// The offset of the chart, in seconds. If the value is greater than 0,
    /// the chart should be played slower than the music, meaning it will lag
    /// behind by the specified number of seconds.
    #[serde(rename = "offset")]
    pub offset: f64,

    /// The list of the judge lines
    #[serde(rename = "judgeLineList")]
    pub judge_line_list: Vec<JudgeLine>,

    /// The list of the block area
    #[serde(rename = "blockAreaList")]
    pub block_area_list: Option<Vec<BlockArea>>,

    /// The format version
    #[serde(skip_deserializing)]
    pub format_version: i32,
}

#[derive(Deserialize, Clone)]
pub struct ChartV1 {
    #[serde(rename = "offset")]
    pub offset: f64,
    #[serde(rename = "judgeLineList")]
    pub judge_line_list: Vec<JudgeLineV1>,
    #[serde(rename = "blockAreaList")]
    pub block_area_list: Option<Vec<BlockArea>>,
}

#[derive(Deserialize, Clone)]
pub struct JudgeLine {
    pub bpm: f64,
    #[serde(rename = "notesAbove")]
    pub notes_above: Vec<Note>,
    #[serde(rename = "notesBelow")]
    pub notes_below: Vec<Note>,
    #[serde(rename = "speedEvents")]
    pub speed_events: Vec<Event1>,
    #[serde(rename = "judgeLineMoveEvents")]
    pub move_events: Vec<Event4>,
    #[serde(rename = "judgeLineRotateEvents")]
    pub rotate_events: Vec<Event2>,
    #[serde(rename = "judgeLineDisappearEvents")]
    pub alpha_events: Vec<Event2>,
}

#[derive(Deserialize, Clone)]
pub struct JudgeLineV1 {
    pub bpm: f64,
    #[serde(rename = "notesAbove")]
    pub notes_above: Vec<Note>,
    #[serde(rename = "notesBelow")]
    pub notes_below: Vec<Note>,
    #[serde(rename = "speedEvents")]
    pub speed_events: Vec<Event1>,
    #[serde(rename = "judgeLineMoveEvents")]
    pub move_events: Vec<Event2>,
    #[serde(rename = "judgeLineRotateEvents")]
    pub rotate_events: Vec<Event2>,
    #[serde(rename = "judgeLineDisappearEvents")]
    pub alpha_events: Vec<Event2>,
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum NoteType {
    Tap,
    Drag,
    Hold,
    Flick,
}

impl TryFrom<i32> for NoteType {
    type Error = ();

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Tap),
            2 => Ok(Self::Drag),
            3 => Ok(Self::Hold),
            4 => Ok(Self::Flick),
            _ => Err(()),
        }
    }
}

impl From<NoteType> for i8 {
    fn from(value: NoteType) -> Self {
        match value {
            NoteType::Tap => 1,
            NoteType::Drag => 2,
            NoteType::Hold => 3,
            NoteType::Flick => 4,
        }
    }
}

impl<'de> Deserialize<'de> for NoteType {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let i = i32::deserialize(deserializer)?;
        Self::try_from(i).map_err(|()| {
            serde::de::Error::invalid_value(serde::de::Unexpected::Signed(0), &"1, 2, 3 or 4")
        })
    }
}

#[derive(Deserialize, Clone)]
pub struct Note {
    #[serde(rename = "type")]
    pub r#type: NoteType,
    pub time: i32,
    #[serde(rename = "positionX")]
    pub position_x: f64,
    #[serde(rename = "holdTime")]
    pub hold_time: f64,
    pub speed: f64,
    #[serde(rename = "floorPosition")]
    pub floor_position: f64,
}

#[derive(Deserialize, Clone)]
pub struct Event1 {
    #[serde(rename = "startTime")]
    pub start_time: f64,
    #[serde(rename = "endTime")]
    pub end_time: f64,
    pub value: f64,
}

#[derive(Deserialize, Clone)]
pub struct Event2 {
    #[serde(rename = "startTime")]
    pub start_time: f64,
    #[serde(rename = "endTime")]
    pub end_time: f64,
    pub start: f64,
    pub end: f64,
}

#[derive(Deserialize, Clone)]
pub struct Event4 {
    #[serde(rename = "startTime")]
    pub start_time: f64,
    #[serde(rename = "endTime")]
    pub end_time: f64,
    pub start: f64,
    pub end: f64,
    pub start2: f64,
    pub end2: f64,
}

#[derive(Deserialize, Clone, Default)]
pub struct BlockArea {
    #[serde(rename = "topRightPercentage")]
    pub top_right_percentage: BlockAreaPosition,
    #[serde(rename = "bottomLeftPercentage")]
    pub bottom_left_percentage: BlockAreaPosition,
    #[serde(rename = "appearTime")]
    pub appear_time: f64,
    #[serde(rename = "enableTime")]
    pub enable_time: f64,
    #[serde(rename = "disableTime")]
    pub disable_time: f64,
    #[serde(rename = "disappearTime")]
    pub disappear_time: f64,
    #[serde(rename = "isSubtract")]
    pub is_subtract: bool,
    #[serde(rename = "rotateEvents")]
    pub rotate_events: Vec<BlockAreaRotateEvent>,
    #[serde(rename = "moveEvents")]
    pub move_events: Vec<BlockAreaMoveEvent>,
    #[serde(rename = "scaleEvents")]
    pub scale_events: Vec<BlockAreaScaleEvent>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct BlockAreaPosition {
    pub x: f64,
    pub y: f64,
}

impl Default for BlockAreaPosition {
    fn default() -> Self {
        Self { x: 0.5, y: 0.5 }
    }
}

impl BlockAreaPosition {
    pub fn to_coord(&self, rect: &math::Rect) -> geo::Coord {
        geo::Coord {
            x: (self.x - 0.5) * rect.width,
            y: (self.y - 0.5) * rect.height,
        }
    }
}

#[derive(Deserialize, Clone)]
pub struct BlockAreaRotateEvent {
    pub anchor: BlockAreaPosition,
    pub time: f64,
    #[serde(rename = "easeType")]
    pub ease_type: u32,
    pub rotation: f64,
}

#[derive(Deserialize, Clone)]
pub struct BlockAreaMoveEvent {
    #[serde(rename = "endPosition")]
    pub end_position: BlockAreaPosition,
    pub time: f64,
    #[serde(rename = "easeTypeX")]
    pub ease_type_x: u32,
    #[serde(rename = "easeTypeY")]
    pub ease_type_y: u32,
}

#[derive(Deserialize, Clone)]
pub struct BlockAreaScaleEvent {
    pub anchor: BlockAreaPosition,
    pub time: f64,
    #[serde(rename = "easeTypeX")]
    pub ease_type_x: u32,
    #[serde(rename = "easeTypeY")]
    pub ease_type_y: u32,
    pub scale: BlockAreaPosition,
}

pub trait BlockAreaTrait {
    fn time(&self) -> f64;
}

impl BlockAreaTrait for BlockAreaMoveEvent {
    fn time(&self) -> f64 {
        self.time
    }
}

impl BlockAreaTrait for BlockAreaScaleEvent {
    fn time(&self) -> f64 {
        self.time
    }
}

impl BlockAreaTrait for BlockAreaRotateEvent {
    fn time(&self) -> f64 {
        self.time
    }
}

pub trait WithValue<T> {
    fn get_value(&self) -> (T, T);
    fn zero() -> (T, T);
}

impl WithValue<f64> for Event1 {
    fn get_value(&self) -> (f64, f64) {
        (self.value, self.value)
    }
    fn zero() -> (f64, f64) {
        (0.0, 0.0)
    }
}

impl WithValue<f64> for Event2 {
    fn get_value(&self) -> (f64, f64) {
        (self.start, self.end)
    }
    fn zero() -> (f64, f64) {
        (0.0, 0.0)
    }
}

impl WithValue<(f64, f64)> for Event4 {
    fn get_value(&self) -> ((f64, f64), (f64, f64)) {
        ((self.start, self.end), (self.start2, self.end2))
    }
    fn zero() -> ((f64, f64), (f64, f64)) {
        ((0.0, 0.0), (0.0, 0.0))
    }
}

#[derive(PartialEq)]
pub enum TimeState {
    Early,
    During(f64),
    Late,
}

pub trait WithTimeRange {
    fn time_start(&self) -> f64;
    fn time_end(&self) -> f64;
    fn time_length(&self) -> f64 {
        self.time_end() - self.time_start()
    }
    fn check_time(&self, time: f64) -> TimeState {
        match time {
            x if x < self.time_start() => TimeState::Early,
            x if x > self.time_end() => TimeState::Late,
            x => TimeState::During((x - self.time_start()) / self.time_length()),
        }
    }
}

impl WithTimeRange for Event1 {
    fn time_start(&self) -> f64 {
        self.start_time
    }
    fn time_end(&self) -> f64 {
        self.end_time
    }
}

impl WithTimeRange for Event2 {
    fn time_start(&self) -> f64 {
        self.start_time
    }
    fn time_end(&self) -> f64 {
        self.end_time
    }
}

impl WithTimeRange for Event4 {
    fn time_start(&self) -> f64 {
        self.start_time
    }
    fn time_end(&self) -> f64 {
        self.end_time
    }
}

impl<'de> Deserialize<'de> for ChartRaw {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = serde_json::Value::deserialize(deserializer)?;
        let version = value
            .get("formatVersion")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| serde::de::Error::missing_field("formatVersion"))?;
        match version {
            1 => Ok(Self::V1(
                serde_json::from_value::<ChartV1>(value).map_err(serde::de::Error::custom)?,
            )),
            3 => Ok(Self::V3(
                serde_json::from_value::<Chart>(value).map_err(serde::de::Error::custom)?,
            )),
            _ => Err(serde::de::Error::custom(format!(
                "unknown version: {version}"
            ))),
        }
    }
}

impl ChartRaw {
    /// Convert any chart to standard v3 format
    #[must_use]
    pub fn convert_to_v3(self) -> Chart {
        match self {
            Self::V1(v1) => Chart {
                offset: v1.offset,
                judge_line_list: v1
                    .judge_line_list
                    .into_iter()
                    .map(std::convert::Into::into)
                    .collect(),
                block_area_list: v1.block_area_list,
                format_version: 1,
            },
            Self::V3(v3) => Chart {
                format_version: 3,
                ..v3
            },
        }
    }
}

impl From<JudgeLineV1> for JudgeLine {
    fn from(value: JudgeLineV1) -> Self {
        let v2_move_event = value
            .move_events
            .into_iter()
            .map(|it| {
                let start_x = (it.start / 1000.0).floor();
                let start_y = start_x.mul_add(-1000.0, it.start);
                let end_x = (it.end / 1000.0).floor();
                let end_y = end_x.mul_add(-1000.0, it.end);
                Event4 {
                    start_time: it.start_time,
                    end_time: it.end_time,
                    start: start_x / 880.0,
                    end: end_x / 880.0,
                    start2: start_y / 520.0,
                    end2: end_y / 520.0,
                }
            })
            .collect();
        Self {
            bpm: value.bpm,
            notes_above: value.notes_above,
            notes_below: value.notes_below,
            speed_events: value.speed_events,
            move_events: v2_move_event,
            rotate_events: value.rotate_events,
            alpha_events: value.alpha_events,
        }
    }
}
