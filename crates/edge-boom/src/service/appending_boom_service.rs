use edge_core::domain::{Animation, AnimationKind, Switch};
use log::debug;

use crate::service::BoomService;

/// Always adds the definitions at the end.  They never replace others, although
/// all animations have the same name, and all switches too.
pub struct AppendingBoomService;

impl BoomService for AppendingBoomService {
    /// A record has 23 bytes: the kind, the last name (9 bytes), the first name (9
    /// bytes) and the speed (4 bytes, of which only two are used).
    fn add_animations(&self, lump: &[u8], animations: &mut Vec<Animation>) {
        for record in lump.as_chunks::<23>().0 {
            if record[0] & 0x80 != 0 { // end marker
                break;
            }
            let speed = i32::from(u16::from_le_bytes([record[19], record[20]]));

            // make sure names are NUL-terminated
            let first = name(&record[10..18]);
            // The C++ code forgets this for the last name, which can therefore have
            // nine characters.  See number 11 in `docs/observed-bugs.md`.
            let last = name(&record[1..10]);

            debug!("- ANIMATED LUMP: start '{first}' : end '{last}'");

            // ignore zero-length names
            if first.is_empty() || last.is_empty() {
                continue;
            }
            let is_texture = record[0] & 1 != 0;
            animations.push(Animation {
                kind: if is_texture { AnimationKind::Texture } else { AnimationKind::Flat },
                speed: speed.max(1),
                first,
                last,
                ..Animation::new("BOOM_ANIM".to_owned())
            });
        }
    }

    /// A record has 20 bytes: the name when off (9 bytes), the name when on (9
    /// bytes) and the version of Doom which has the switch (2 bytes).  EDGE uses all
    /// switches, whatever their version.
    fn add_switches(&self, lump: &[u8], switches: &mut Vec<Switch>) {
        for record in lump.as_chunks::<20>().0 {
            if record[18] == 0 { // end marker
                break;
            }

            // make sure names are NUL-terminated
            let on_texture = name(&record[9..17]);
            let off_texture = name(&record[0..8]);

            debug!("- SWITCHES LUMP: off '{off_texture}' : on '{on_texture}'");

            // ignore zero-length names
            if off_texture.is_empty() || on_texture.is_empty() {
                continue;
            }
            switches.push(Switch {
                on_texture,
                off_texture,
                ..Switch::new("BOOM_SWITCH".to_owned())
            });
        }
    }
}

/// The text before the first zero.  Each character is one byte.
fn name(bytes: &[u8]) -> String {
    bytes.iter().take_while(|&&byte| byte != 0).map(|&byte| char::from(byte)).collect()
}
