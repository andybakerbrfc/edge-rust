use edge_core::domain::LineTypeId;

/// A sliding door which moves or is open (`slider_move_t`).
///
/// How far it is open is [`Line::opening`](crate::domain::Line::opening), because this
/// can be seen.
#[derive(Clone, Debug, PartialEq)]
pub struct SliderMove {
    /// Its `sliding_door` has the speed and the sounds (`info`).
    pub line_type: LineTypeId,
    /// target distance
    pub target: f32,
    /// length of line
    pub line_length: f32,
    pub direction: SliderDirection,
    /// tics to wait at the top
    pub waited: i32,
    pub sound_started: bool,
    pub final_open: bool,
}

/// 1 = opening, 0 = waiting, -1 = closing
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SliderDirection {
    Opening,
    Waiting,
    Closing,
}
