//! Parts of a level for the tests.

use edge::play::ddf::attack::atkdef_c;
use edge::play::ddf::line::linetype_c;
use edge::play::ddf::thing::mobjtype_c;
use edge::play::ddf::weapon::weapondef_c;
use edge::play::e_player::player_t;
use edge::play::p_mobj::mobj_t;
use edge::play::rad_defs::{rad_script_t, rad_trigger_t, rts_state_t};
use edge::play::r_defs::{extrafloor_t, line_t, sector_t, side_t, subsector_t, touch_node_t};

/// An object of C++ in which every number is 0 and every pointer is null.
pub fn zeroed<T>() -> Box<T> {
    // SAFETY: only called for the structures below, where this is valid
    unsafe { Box::new(std::mem::zeroed()) }
}

pub fn sector() -> Box<sector_t> {
    zeroed()
}

pub fn extrafloor() -> Box<extrafloor_t> {
    zeroed()
}

pub fn line() -> Box<line_t> {
    zeroed()
}

pub fn side() -> Box<side_t> {
    zeroed()
}

pub fn subsector() -> Box<subsector_t> {
    zeroed()
}

pub fn mobjtype() -> Box<mobjtype_c> {
    zeroed()
}

pub fn linetype() -> Box<linetype_c> {
    zeroed()
}

pub fn mobj() -> Box<mobj_t> {
    zeroed()
}

pub fn attack() -> Box<atkdef_c> {
    zeroed()
}

pub fn player() -> Box<player_t> {
    zeroed()
}

pub fn weapondef() -> Box<weapondef_c> {
    zeroed()
}

pub fn rad_script() -> Box<rad_script_t> {
    zeroed()
}

pub fn rad_trigger() -> Box<rad_trigger_t> {
    zeroed()
}

pub fn rts_state() -> Box<rts_state_t> {
    zeroed()
}

/// Puts the object into the list of things in the sector.  The result must be
/// kept as long as the sector is used.
pub fn touch(sector: &mut sector_t, mo: &mut mobj_t) -> Box<touch_node_t> {
    let mut node: Box<touch_node_t> = zeroed();
    node.mo = mo;
    node.sec_next = sector.touch_things;
    sector.touch_things = &mut *node;
    node
}
