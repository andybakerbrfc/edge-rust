use crate::domain::RadScriptDefines;

/// The contents of one RTS file or lump.
///
/// Reading a file changes nothing else.  `RadScriptService::load` combines the
/// results of all files.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptFile {
    /// The names which later files can use: those of this file and of the ones
    /// before it.
    pub defines: RadScriptDefines,
    /// In the order of the text.
    pub blocks: Vec<RadScriptBlock>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RadScriptBlock {
    /// `#CLEARALL`: forget all scripts before this, including those of other
    /// files.
    ClearAll,
    Map(RadScriptMap),
}

/// `START_MAP` to `END_MAP`.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptMap {
    /// In upper case.  `ALL` is for all levels.
    pub name: String,
    pub triggers: Vec<RadScriptTrigger>,
}

/// `RADIUS_TRIGGER` or `RECT_TRIGGER` to `END_RADIUS_TRIGGER`.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptTrigger {
    pub shape: RadScriptShape,
    /// The numbers which describe the place.
    pub parameters: Vec<String>,
    pub line: u32,
    /// Properties and actions.
    pub commands: Vec<RadScriptCommand>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RadScriptShape {
    /// `x y radius`, and optionally `low_z high_z`.
    Radius,
    /// `x1 y1 x2 y2`, and optionally `z1 z2`.
    Rect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptCommand {
    /// The usual spelling, such as `TIP_SET_POS`, however it is written in the
    /// file.
    pub name: &'static str,
    /// Texts still have their quotes, and expressions their brackets.  Each
    /// character is one byte of the file.
    pub parameters: Vec<String>,
    pub line: u32,
}
