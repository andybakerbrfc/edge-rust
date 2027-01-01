use edge_core::domain::{
    ExitKind, HeightBase, HeightReference, LightKind, MovementKind, MovingPlane,
};
use edge_parse::domain::{SourceProblem, same_name};

use crate::service::entry_target::match_field;
use crate::service::value_reader::ValueReader;

/// `exit_types`
const EXITS: &[(&str, ExitKind)] = &[
    ("NONE", ExitKind::None),
    ("NORMAL", ExitKind::Normal),
    ("SECRET", ExitKind::Secret),
    // -AJA- backwards compatibility cruft...
    ("EXIT", ExitKind::Normal),
];

/// `light_types`
const LIGHTS: &[(&str, LightKind)] = &[
    ("NONE", LightKind::None),
    ("SET", LightKind::Set),
    ("FADE", LightKind::Fade),
    ("STROBE", LightKind::Strobe),
    ("FLASH", LightKind::Flash),
    ("GLOW", LightKind::Glow),
    ("FLICKER", LightKind::FireFlicker),
];

/// `movement_types`
const MOVEMENTS: &[(&str, MovementKind)] = &[
    ("MOVE", MovementKind::Once),
    ("MOVEWAITRETURN", MovementKind::MoveWaitReturn),
    ("CONTINUOUS", MovementKind::Continuous),
    ("PLAT", MovementKind::Plat),
    ("BUILDSTAIRS", MovementKind::Stairs),
    ("STOP", MovementKind::Stop),
    ("TOGGLE", MovementKind::Toggle),
    ("ELEVATOR", MovementKind::Elevator),
];

const FLOOR: HeightReference = HeightReference::new(HeightBase::Current);
const TRIGGER: HeightReference = HeightReference::new(HeightBase::Trigger);
const SURROUNDING: HeightReference = HeightReference::new(HeightBase::Surrounding);
const NEXT: HeightReference = HeightReference { next: true, ..SURROUNDING };

/// `reference_types`
const REFERENCES: &[(&str, HeightReference)] = &[
    ("ABSOLUTE", HeightReference::new(HeightBase::Absolute)),
    ("FLOOR", FLOOR),
    ("CEILING", HeightReference { ceiling: true, ..FLOOR }),
    ("TRIGGERFLOOR", TRIGGER),
    ("TRIGGERCEILING", HeightReference { ceiling: true, ..TRIGGER }),
    // Note that LOSURROUNDINGFLOOR has the REF_INCLUDE flag, but the
    // others do not.  It's there to maintain backwards compatibility.
    //
    ("LOSURROUNDINGCEILING", HeightReference { ceiling: true, ..SURROUNDING }),
    ("HISURROUNDINGCEILING", HeightReference { ceiling: true, highest: true, ..SURROUNDING }),
    ("LOSURROUNDINGFLOOR", HeightReference { include: true, ..SURROUNDING }),
    ("HISURROUNDINGFLOOR", HeightReference { highest: true, ..SURROUNDING }),
    // Note that REF_HIGHEST is used for the NextLowest types, and
    // vice versa, which may seem strange.  It's because the next
    // lowest sector is actually the highest of all adjacent sectors
    // that are lower than the current sector.
    //
    ("NEXTLOWESTFLOOR", HeightReference { highest: true, ..NEXT }),
    ("NEXTHIGHESTFLOOR", NEXT),
    ("NEXTLOWESTCEILING", HeightReference { ceiling: true, highest: true, ..NEXT }),
    ("NEXTHIGHESTCEILING", HeightReference { ceiling: true, ..NEXT }),
    ("LOWESTBOTTOMTEXTURE", HeightReference::new(HeightBase::LowestLowerTexture)),
];

/// The fields of the groups `FLOOR` and `CEILING` (`floor_commands`).
pub fn set_plane(
    plane: &mut MovingPlane,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        // Get movement types: MoveWaitReturn etc
        "TYPE" => reader.choice(value, MOVEMENTS, "Unknown Movement type", &mut plane.kind)?,
        "SPEED_UP" => plane.speed_up = reader.float(value)?,
        "SPEED_DOWN" => plane.speed_down = reader.float(value)?,
        "DEST_REF" => set_reference(&mut plane.destination_reference, value, reader)?,
        "DEST_OFFSET" => plane.destination = reader.float(value)?,
        "OTHER_REF" => set_reference(&mut plane.other_reference, value, reader)?,
        "OTHER_OFFSET" => plane.other = reader.float(value)?,
        "CRUSH_DAMAGE" => reader.read_integer(value, &mut plane.crush_damage)?,
        "TEXTURE" => plane.texture = reader.lump_name(value)?,
        "PAUSE_TIME" => reader.read_time(value, &mut plane.pause_time)?,
        "WAIT_TIME" => reader.read_time(value, &mut plane.wait_time)?,
        "SFX_START" => plane.start_sound = reader.sound_name(value)?,
        "SFX_UP" => plane.up_sound = reader.sound_name(value)?,
        "SFX_DOWN" => plane.down_sound = reader.sound_name(value)?,
        "SFX_STOP" => plane.stop_sound = reader.sound_name(value)?,
        "SCROLL_ANGLE" => plane.scroll_angle = reader.angle(value)?,
        "SCROLL_SPEED" => plane.scroll_speed = reader.float(value)?,
        "IGNORE_TEXTURE" => plane.ignore_texture = reader.boolean(value)?,
    })
}

/// Get surroundingsectorceiling/floorheight etc (`DDF_SectGetDestRef`)
fn set_reference(
    reference: &mut HeightReference,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    // check for modifier flags
    if same_name(text, "INCLUDE") {
        reference.include = true;
        return Ok(());
    }
    if same_name(text, "EXCLUDE") {
        reference.include = false;
        return Ok(());
    }
    reader.choice(text, REFERENCES, "Unknown Reference Point", reference)
}

/// Get the exit type (`DDF_SectGetExit`)
pub fn set_exit(
    exit: &mut ExitKind,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    reader.choice(text, EXITS, "Unknown Exit type", exit)
}

/// Get the light type (`DDF_SectGetLighttype`)
pub fn set_light_kind(
    light: &mut LightKind,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    reader.choice(text, LIGHTS, "Unknown light type", light)
}
