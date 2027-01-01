use crate::domain::Action;

/// One step in the life of a thing or weapon: what it looks like, for how long,
/// and what it does (`state_t`).
///
/// -KM- 1998/11/25 All weapon related states are out
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub graphic: StateGraphic,
    /// brightness (0 to 255)
    pub bright: u8,
    /// The state belongs to a weapon (`SFF_Weapon`).
    pub is_weapon: bool,
    /// duration in tics.  -1 for ever
    pub tics: i32,
    /// label for state.  Only the first state after a label has it.
    pub label: Option<String>,
    /// routine to be performed, with its parameter
    pub action: Option<Action>,
    /// next state ref.  `None` means "remove me"
    pub next: Option<StateId>,
    /// jump state ref.  The state to which some actions jump.
    pub jump: Option<StateId>,
}

/// The position of a state in [`Definitions::states`](crate::domain::Definitions).
///
/// C++ also has a state 0 which means "none" (`S_NULL`), so its numbers are larger
/// by one.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StateId(pub usize);

#[derive(Clone, Debug, PartialEq)]
pub enum StateGraphic {
    Sprite {
        /// Four characters.  `None` for the sprite `NULL`.
        name: Option<String>,
        /// frame ref (begins at 0)
        frame: u8,
    },
    /// `SFF_Model`
    Model {
        name: Option<String>,
        frame: ModelFrame,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub enum ModelFrame {
    /// (begins at 0)
    Number(i16),
    /// model frame name like "run2" (`SFF_Unmapped`)
    Name(String),
}

/// The states of a thing or weapon (`state_group_t`).  Each entry of a file which
/// changes the definition adds a range, and a template is a copy of the ranges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StateGroup {
    /// The first and the last state of each range.
    pub ranges: Vec<(StateId, StateId)>,
}

impl StateGroup {
    /// The newest state with this label (`DDF_StateFindLabel`).  `has_label` tells
    /// whether a state has a label.
    pub fn find_label(
        &self,
        label: &str,
        has_label: impl Fn(StateId, &str) -> bool,
    ) -> Option<StateId> {
        let ranges = self.ranges.iter().rev();
        let mut ids = ranges.flat_map(|&(first, last)| (first.0..=last.0).rev().map(StateId));
        ids.find(|&id| has_label(id, label))
    }

    /// The state is in one of the ranges (`DDF_StateGroupHasState`).
    pub fn contains(&self, id: StateId) -> bool {
        self.ranges.iter().any(|&(first, last)| first <= id && id <= last)
    }
}
