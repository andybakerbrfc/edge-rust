//! The play simulation, moved from C++ file by file (step 4 of
//! `docs/rust-migration.md`).
//!
//! C++ still uses the same objects.  So the code here reads and writes single
//! fields through pointers, and never has a Rust reference to a whole object
//! while it calls C++.

pub mod constants;
pub mod cpp;
pub mod ddf;
pub mod dm_defs;
pub mod e_player;
pub mod opaque;
pub mod p_action;
pub mod p_blockmap;
pub mod p_bot;
pub mod p_enemy;
pub mod p_forces;
pub mod p_inter;
pub mod p_lights;
pub mod p_local;
pub mod p_map;
pub mod p_maputl;
pub mod p_mobj;
pub mod p_plane;
pub mod p_setup;
pub mod p_sight;
pub mod p_spec;
pub mod p_switch;
pub mod p_telept;
pub mod p_tick;
pub mod p_user;
pub mod p_weapon;
pub mod rad_act;
pub mod rad_defs;
pub mod rad_trig;
pub mod r_defs;
pub mod r_misc;
pub mod std_sort;

/// Checks the size of a structure and the offset of each field.
macro_rules! layout {
    ($name:ident: $size:literal { $($field:ident: $offset:literal,)* }) => {
        const _: () = {
            assert!(size_of::<$name>() == $size);
            $(assert!(std::mem::offset_of!($name, $field) == $offset);)*
        };
    };
}
use layout;

/// Ends the program if the condition is false, as `SYS_ASSERT` in
/// `cpp/epi/asserts.h`.
macro_rules! SYS_ASSERT {
    ($cond:expr) => {
        if !$cond {
            I_Error(&format!(
                "Assertion '{}' failed ({}:{}).\n",
                stringify!($cond),
                file!(),
                line!()
            ));
        }
    };
}
use SYS_ASSERT;
