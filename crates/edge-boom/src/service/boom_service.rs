use edge_core::domain::{Animation, Switch};

/// Must be called for each WAD directly after the DDF lump of the same kind has
/// been used, and before the next WAD, as in `W_ReadDDF`.  Otherwise,
/// `#CLEARALL` in a DDF lump forgets the wrong definitions, and the order in
/// which they have priority is different.
pub trait BoomService {
    /// Adds the animations in an `ANIMATED` lump (`DDF_ParseANIMATED`).
    fn add_animations(&self, lump: &[u8], animations: &mut Vec<Animation>);

    /// Adds the switches in a `SWITCHES` lump (`DDF_ParseSWITCHES`).
    fn add_switches(&self, lump: &[u8], switches: &mut Vec<Switch>);
}
