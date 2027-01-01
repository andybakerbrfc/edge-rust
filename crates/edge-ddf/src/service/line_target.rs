// Line Definitions Setup and Parser Code
//
// -KM- 1998/09/01 Written.
// -ACB- 1998/09/06 Beautification: cleaned up so I can read it :).
// -KM- 1998/10/29 New types of linedefs added: colourmap, sound, friction, gravity
//                  auto, singlesided, music, lumpcheck
//                  Removed sector movement to ddf_main.c, so can be accesed by
//                  ddf_sect.c
//
// -ACB- 2001/02/04 DDF_GetSecHeightReference moved to p_plane.c

use edge_core::domain::{
    Activators, Definitions, ExitKind, ExtraFloorKind, Keys, LineEffects, LineFlags, LineTrigger,
    LineType, PortalEffects, SectorEffects, SlideKind, SlidingDoor, SlopeKinds, TeleportFlags,
    TriggerEffect, WallParts,
};
use edge_parse::domain::{
    FlagName, SourceProblem, find_choice, leading_float, leading_integer, same_name,
};

use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::plane_fields::{set_exit, set_light_kind, set_plane};
use crate::service::value_reader::ValueReader;

/// -KM- 1999/01/29 Improved scrolling.
///
/// Old fields for scrolling, which become a speed at the end of the entry.
#[derive(Clone, Copy)]
pub struct OldScroller {
    speed: f32,
    // `scrolldirs_e`
    vertical: bool,
    up: bool,
    horizontal: bool,
    left: bool,
}

impl Default for OldScroller {
    fn default() -> OldScroller {
        OldScroller { speed: 1.0, vertical: false, up: false, horizontal: false, left: false }
    }
}

/// `s_keys`
///
/// FIXME: use keytype_names (in ddf_mobj.c)
const KEYS: &[(&str, Keys)] = &[
    ("NONE", Keys::NONE),
    ("BLUE_CARD", Keys::BLUE_CARD),
    ("YELLOW_CARD", Keys::YELLOW_CARD),
    ("RED_CARD", Keys::RED_CARD),
    ("BLUE_SKULL", Keys::BLUE_SKULL),
    ("YELLOW_SKULL", Keys::YELLOW_SKULL),
    ("RED_SKULL", Keys::RED_SKULL),
    ("GREEN_CARD", Keys::GREEN_CARD),
    ("GREEN_SKULL", Keys::GREEN_SKULL),
    ("GOLD_KEY", Keys::GOLD_KEY),
    ("SILVER_KEY", Keys::SILVER_KEY),
    ("BRASS_KEY", Keys::BRASS_KEY),
    ("COPPER_KEY", Keys::COPPER_KEY),
    ("STEEL_KEY", Keys::STEEL_KEY),
    ("WOODEN_KEY", Keys::WOODEN_KEY),
    ("FIRE_KEY", Keys::FIRE_KEY),
    ("WATER_KEY", Keys::WATER_KEY),
    // backwards compatibility
    (
        "REQUIRES_ALL",
        Keys::STRICTLY_ALL
            .and(Keys::BLUE_CARD)
            .and(Keys::YELLOW_CARD)
            .and(Keys::RED_CARD)
            .and(Keys::BLUE_SKULL)
            .and(Keys::YELLOW_SKULL)
            .and(Keys::RED_SKULL),
    ),
];

/// `s_trigger`
const TRIGGERS: &[(&str, LineTrigger)] = &[
    ("WALK", LineTrigger::Walkable),
    ("PUSH", LineTrigger::Pushable),
    ("SHOOT", LineTrigger::Shootable),
    ("MANUAL", LineTrigger::Manual),
];

/// `s_activators`
const ACTIVATORS: &[(&str, Activators)] = &[
    ("PLAYER", Activators::PLAYER),
    ("MONSTER", Activators::MONSTER),
    ("OTHER", Activators::OTHER),
    ("NOBOT", Activators::NO_BOT),
    // obsolete stuff
    ("MISSILE", Activators::NONE),
];

/// `extrafloor_types`
const EXTRA_FLOORS: &[FlagName<ExtraFloorKind>] = &[
    // definers:
    FlagName("THIN", ExtraFloorKind::PRESENT, true),
    FlagName("THICK", ExtraFloorKind::PRESENT.and(ExtraFloorKind::THICK), true),
    FlagName("LIQUID", ExtraFloorKind::PRESENT.and(ExtraFloorKind::LIQUID), true),
    // modifiers:
    FlagName("SEE_THROUGH", ExtraFloorKind::SEE_THROUGH, true),
    FlagName("WATER", ExtraFloorKind::WATER, true),
    FlagName("SHADE", ExtraFloorKind::NO_SHADE, false),
    FlagName("FLOODER", ExtraFloorKind::FLOODER, true),
    FlagName("SIDE_UPPER", ExtraFloorKind::SIDE_UPPER, true),
    FlagName("SIDE_LOWER", ExtraFloorKind::SIDE_LOWER, true),
    FlagName("SIDE_MIDY", ExtraFloorKind::SIDE_MID_Y, true),
    FlagName("BOOMTEX", ExtraFloorKind::BOOM_TEXTURE, true),
    // backwards compatibility...
    FlagName("FALL_THROUGH", ExtraFloorKind::LIQUID, true),
    FlagName("SHOOT_THROUGH", ExtraFloorKind::NONE, true),
];

/// `TELSP_AllSame`
const ALL_SAME: TeleportFlags = TeleportFlags::RELATIVE
    .and(TeleportFlags::SAME_HEIGHT)
    .and(TeleportFlags::SAME_SPEED)
    .and(TeleportFlags::SAME_OFFSET);

/// `TELSP_Preserve`
const PRESERVE: TeleportFlags = TeleportFlags::SAME_ABSOLUTE_DIRECTION
    .and(TeleportFlags::SAME_HEIGHT)
    .and(TeleportFlags::SAME_SPEED);

/// `teleport_specials`
const TELEPORT_SPECIALS: &[FlagName<TeleportFlags>] = &[
    FlagName("RELATIVE", TeleportFlags::RELATIVE, true),
    FlagName("SAME_HEIGHT", TeleportFlags::SAME_HEIGHT, true),
    FlagName("SAME_SPEED", TeleportFlags::SAME_SPEED, true),
    FlagName("SAME_OFFSET", TeleportFlags::SAME_OFFSET, true),
    FlagName("ALL_SAME", ALL_SAME, true),
    FlagName("LINE", TeleportFlags::LINE, true),
    FlagName("FLIPPED", TeleportFlags::FLIPPED, true),
    FlagName("SILENT", TeleportFlags::SILENT, true),
    // these modes are deprecated (kept for B.C.)
    FlagName("SAME_DIR", TeleportFlags::SAME_ABSOLUTE_DIRECTION, true),
    FlagName("ROTATE", TeleportFlags::ROTATE, true),
    FlagName("PRESERVE", PRESERVE, true),
];

/// `scrollpart_specials`
const WALL_PARTS: &[FlagName<WallParts>] = &[
    FlagName("RIGHT_UPPER", WallParts::RIGHT_UPPER, true),
    FlagName("RIGHT_MIDDLE", WallParts::RIGHT_MIDDLE, true),
    FlagName("RIGHT_LOWER", WallParts::RIGHT_LOWER, true),
    FlagName("RIGHT", WallParts::RIGHT, true),
    FlagName("LEFT_UPPER", WallParts::LEFT_UPPER, true),
    FlagName("LEFT_MIDDLE", WallParts::LEFT_MIDDLE, true),
    FlagName("LEFT_LOWER", WallParts::LEFT_LOWER, true),
    FlagName("LEFT", WallParts::LEFT, true),
    FlagName("LEFT_REVERSE_X", WallParts::LEFT_REVERSE_X, true),
    FlagName("LEFT_REVERSE_Y", WallParts::LEFT_REVERSE_Y, true),
];

/// `line_specials`
const SPECIALS: &[FlagName<LineFlags>] = &[
    FlagName("MUST_REACH", LineFlags::MUST_REACH, true),
    FlagName("SWITCH_SEPARATE", LineFlags::SWITCH_SEPARATE, true),
    FlagName("BACK_SECTOR", LineFlags::BACK_SECTOR, true),
];

/// `slidingdoor_names`
const SLIDERS: &[(&str, SlideKind)] = &[
    ("NONE", SlideKind::None),
    ("LEFT", SlideKind::Left),
    ("RIGHT", SlideKind::Right),
    ("CENTER", SlideKind::Centre),
    ("CENTRE", SlideKind::Centre), // synonym
];

/// `line_effect_names`
const LINE_EFFECTS: &[FlagName<LineEffects>] = &[
    FlagName("TRANSLUCENT", LineEffects::TRANSLUCENCY, true),
    FlagName("VECTOR_SCROLL", LineEffects::VECTOR_SCROLL, true),
    FlagName("OFFSET_SCROLL", LineEffects::OFFSET_SCROLL, true),
    FlagName("SCALE_TEX", LineEffects::SCALE, true),
    FlagName("SKEW_TEX", LineEffects::SKEW, true),
    FlagName("LIGHT_WALL", LineEffects::LIGHT_WALL, true),
    FlagName("UNBLOCK_THINGS", LineEffects::UNBLOCK_THINGS, true),
    FlagName("BLOCK_SHOTS", LineEffects::BLOCK_SHOTS, true),
    FlagName("BLOCK_SIGHT", LineEffects::BLOCK_SIGHT, true),
];

/// `sector_effect_names`
const SECTOR_EFFECTS: &[FlagName<SectorEffects>] = &[
    FlagName("LIGHT_FLOOR", SectorEffects::LIGHT_FLOOR, true),
    FlagName("LIGHT_CEILING", SectorEffects::LIGHT_CEILING, true),
    FlagName("SCROLL_FLOOR", SectorEffects::SCROLL_FLOOR, true),
    FlagName("SCROLL_CEILING", SectorEffects::SCROLL_CEILING, true),
    FlagName("PUSH_THINGS", SectorEffects::PUSH_THINGS, true),
    FlagName("SET_FRICTION", SectorEffects::SET_FRICTION, true),
    FlagName("WIND_FORCE", SectorEffects::WIND_FORCE, true),
    FlagName("CURRENT_FORCE", SectorEffects::CURRENT_FORCE, true),
    FlagName("POINT_FORCE", SectorEffects::POINT_FORCE, true),
    FlagName("RESET_FLOOR", SectorEffects::RESET_FLOOR, true),
    FlagName("RESET_CEILING", SectorEffects::RESET_CEILING, true),
    FlagName("ALIGN_FLOOR", SectorEffects::ALIGN_FLOOR, true),
    FlagName("ALIGN_CEILING", SectorEffects::ALIGN_CEILING, true),
    FlagName("SCALE_FLOOR", SectorEffects::SCALE_FLOOR, true),
    FlagName("SCALE_CEILING", SectorEffects::SCALE_CEILING, true),
];

/// `portal_effect_names`
const PORTAL_EFFECTS: &[FlagName<PortalEffects>] = &[
    FlagName("STANDARD", PortalEffects::STANDARD, true),
    FlagName("MIRROR", PortalEffects::MIRROR, true),
    FlagName("CAMERA", PortalEffects::CAMERA, true),
];

/// `slope_type_names`
const SLOPES: &[FlagName<SlopeKinds>] = &[
    FlagName("FAKE_FLOOR", SlopeKinds::DETAIL_FLOOR, true),
    FlagName("FAKE_CEILING", SlopeKinds::DETAIL_CEILING, true),
];

// -KM- 1998/10/29 New types of linedefs added: colourmap, sound, friction, gravity
//                  auto, singlesided, music, lumpcheck
//                  Removed sector movement to ddf_main.c, so can be accesed by
//                  ddf_sect.c
//
// -ACB- 2001/02/04 DDF_GetSecHeightReference moved to p_plane.c
//
// The sector movement is in `plane_fields.rs` now.
impl EntryTarget for LineType {
    const FILE: &str = "lines.ddf";
    const LABEL: &str = "linetype";

    type Notes = OldScroller;

    fn models(definitions: &mut Definitions) -> &mut Vec<LineType> {
        &mut definitions.lines
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<LineType, SourceProblem> {
        let number = leading_integer(name, 10).max(0);
        if number == 0 {
            return Err(reader.problem(format!("Bad linetype number in lines.ddf: {name}")));
        }
        Ok(LineType::new(number))
    }

    fn shown_name(&self, entry_name: &str) -> String {
        entry_name.to_owned()
    }

    fn find(models: &[LineType], new: &LineType) -> Option<usize> {
        models.iter().rposition(|line| line.number == new.number)
    }

    fn reset(&mut self, new: LineType) {
        *self = new;
    }

    fn set(
        &mut self,
        notes: &mut OldScroller,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        if let Some(field) = field_of_group(field, "FLOOR") {
            return set_plane(&mut self.floor, field, value, reader);
        }
        if let Some(field) = field_of_group(field, "CEILING") {
            return set_plane(&mut self.ceiling, field, value, reader);
        }
        if let Some(field) = field_of_group(field, "SLIDER") {
            return set_slider(&mut self.slider, field, value, reader);
        }
        // `ladder_commands`
        if let Some(field) = field_of_group(field, "LADDER") {
            return match_field!(field, {
                "HEIGHT" => self.ladder_height = reader.float(value)?,
            });
        }
        match_field!(field, {
            "TEMPLATE" => {
                let number = leading_integer(value, 10).max(0);
                if number == 0 {
                    let message = format!("Bad linetype number for template: {value}");
                    return Err(reader.problem(message));
                }
                let lines = &reader.definitions().lines;
                let found = lines.iter().rposition(|line| line.number == number);
                let message = format!("Unknown linetype template: '{value}'");
                let other = reader.template(lines, found, message)?;
                *self = LineType { number: self.number, ..other.clone() };
            },
            // ignored for backwards compatibility
            "SECSPECIAL" => {},
            // -AJA- backwards compatibility cruft...
            "CRUSH" => {
                // `DDF_LineMakeCrush`
                self.floor.crush_damage = 10;
                self.ceiling.crush_damage = 10;
            },
            "SCROLL" => set_scroller(notes, value, reader)?,
            // The C++ version uses `atof`, which accepts everything.
            "SCROLLING_SPEED" => notes.speed = leading_float(value).unwrap_or(0.0),

            "NEWTRIGGER" => reader.read_integer(value, &mut self.new_trigger)?,
            // Get player/monsters/missiles
            "ACTIVATORS" => {
                let mut activator = Activators::NONE;
                let message = "Unknown Activator type";
                choose(value, ACTIVATORS, message, &mut activator, reader)?;
                self.activators.set(activator, true);
            },
            // Check for walk/push/shoot
            "TYPE" => {
                choose(value, TRIGGERS, "Unknown Trigger type", &mut self.trigger, reader)?;
            },
            "KEYS" => set_keys(&mut self.keys, value, reader)?,
            "FAILED_MESSAGE" => self.failed_message = value.to_owned(),
            "FAILED_SFX" => self.failed_sound = reader.sound_name(value)?,
            "COUNT" => reader.read_integer(value, &mut self.count)?,

            "DONUT" => self.donut.is_donut = reader.boolean(value)?,
            "DONUT_IN_SFX" => self.donut.in_sound = reader.sound_name(value)?,
            "DONUT_IN_SFXSTOP" => self.donut.in_stop_sound = reader.sound_name(value)?,
            "DONUT_OUT_SFX" => self.donut.out_sound = reader.sound_name(value)?,
            "DONUT_OUT_SFXSTOP" => self.donut.out_stop_sound = reader.sound_name(value)?,

            "TELEPORT" => self.teleport.is_teleport = reader.boolean(value)?,
            "TELEPORT_DELAY" => reader.read_time(value, &mut self.teleport.delay)?,
            "TELEIN_EFFECTOBJ" => self.teleport.in_effect = value.to_owned(),
            "TELEOUT_EFFECTOBJ" => self.teleport.out_effect = value.to_owned(),
            // Gets the teleporter special flags.
            //
            // -AJA- 1999/07/12: written.
            "TELEPORT_SPECIAL" => {
                let message = "DDF_LineGetTeleportSpecial: Unknown Special";
                let set = |flag, on| self.teleport.special.set(flag, on);
                reader.flag(value, TELEPORT_SPECIALS, message, set)?;
            },

            "LIGHT_TYPE" => set_light_kind(&mut self.light.kind, value, reader)?,
            "LIGHT_LEVEL" => reader.read_integer(value, &mut self.light.level)?,
            "LIGHT_DARK_TIME" => reader.read_time(value, &mut self.light.dark_time)?,
            "LIGHT_BRIGHT_TIME" => reader.read_time(value, &mut self.light.bright_time)?,
            "LIGHT_CHANCE" => self.light.chance = reader.percent(value)?,
            "LIGHT_SYNC" => reader.read_time(value, &mut self.light.sync)?,
            "LIGHT_STEP" => reader.read_integer(value, &mut self.light.step)?,
            "EXIT" => set_exit(&mut self.exit, value, reader)?,
            "HUB_EXIT" => reader.read_integer(value, &mut self.hub_exit)?,

            "SCROLL_XSPEED" => self.scroll_x_speed = reader.float(value)?,
            "SCROLL_YSPEED" => self.scroll_y_speed = reader.float(value)?,
            "SCROLL_PARTS" => set_wall_parts(&mut self.scroll_parts, value, reader)?,
            "USE_COLOURMAP" => self.colourmap = Some(reader.colourmap_name(value)?),
            "GRAVITY" => self.gravity = Some(reader.float(value)?),
            "FRICTION" => self.friction = Some(reader.float(value)?),
            "VISCOSITY" => self.viscosity = Some(reader.float(value)?),
            "DRAG" => self.drag = Some(reader.float(value)?),
            "AMBIENT_SOUND" => self.ambient_sound = reader.sound_name(value)?,
            "ACTIVATE_SOUND" => self.activate_sound = reader.sound_name(value)?,
            "MUSIC" => reader.read_integer(value, &mut self.music)?,
            "AUTO" => self.automatic = reader.boolean(value)?,
            "SINGLESIDED" => self.single_sided = reader.boolean(value)?,
            // Gets the extra floor type(s).
            //
            // -AJA- 1999/06/21: written.
            // -AJA- 2000/03/27: updated for simpler system.
            "EXTRAFLOOR_TYPE" => {
                if same_name(value, "NONE") {
                    self.extra_floor.kind = ExtraFloorKind::NONE;
                } else {
                    let set = |flag, on| self.extra_floor.kind.set(flag, on);
                    reader.flag(value, EXTRA_FLOORS, "Unknown Extrafloor Type", set)?;
                }
            },
            // `ef_control_types`
            "EXTRAFLOOR_CONTROL" => {
                let controls = [("NONE", false), ("REMOVE", true)];
                let message = "Unknown CONTROL_EXTRAFLOOR tag";
                reader.choice(value, &controls, message, &mut self.extra_floor.removes)?;
            },
            // -AJA- backwards compatibility cruft...
            "TRANSLUCENCY" | "EXTRAFLOOR_TRANSLUCENCY" => {
                self.translucency = reader.percent(value)?;
            },
            "WHEN_APPEAR" => self.when_appear = reader.when_appear(value)?,
            // Gets the line special flags.
            "SPECIAL" => {
                let set = |flag, on| self.special.set(flag, on);
                reader.flag(value, SPECIALS, "Unknown line special", set)?;
            },
            // Gets the line's radius trigger effect.
            "RADIUS_TRIGGER" => {
                let effects = [
                    ("ENABLE_TAGGED", TriggerEffect::Enable),
                    ("DISABLE_TAGGED", TriggerEffect::Disable),
                ];
                let message = "DDF_LineGetRadTrig: Unknown effect";
                reader.choice(value, &effects, message, &mut self.trigger_effect)?;
            },
            // Gets the line effect flags.
            "LINE_EFFECT" => {
                if same_name(value, "NONE") {
                    self.line_effect = LineEffects::NONE;
                } else {
                    let set = |flag, on| self.line_effect.set(flag, on);
                    reader.flag(value, LINE_EFFECTS, "Unknown line effect type", set)?;
                }
            },
            "LINE_PARTS" => set_wall_parts(&mut self.line_parts, value, reader)?,
            // Gets the sector effect flags.
            "SECTOR_EFFECT" => {
                if same_name(value, "NONE") {
                    self.sector_effect = SectorEffects::NONE;
                } else {
                    let set = |flag, on| self.sector_effect.set(flag, on);
                    reader.flag(value, SECTOR_EFFECTS, "Unknown sector effect type", set)?;
                }
            },
            // Gets the portal effect flags.
            "PORTAL_TYPE" => {
                if same_name(value, "NONE") {
                    self.portal_effect = PortalEffects::NONE;
                } else {
                    let set = |flag, on| self.portal_effect.set(flag, on);
                    reader.flag(value, PORTAL_EFFECTS, "Unknown portal type", set)?;
                }
            },
            "SLOPE_TYPE" => {
                if same_name(value, "NONE") {
                    self.slope_type = SlopeKinds::NONE;
                } else {
                    let set = |flag, on| self.slope_type.set(flag, on);
                    reader.flag(value, SLOPES, "Unknown slope type", set)?;
                }
            },
            "COLOUR" => self.effect_colour = reader.colour(value)?,
        })
    }

    fn finish(
        &mut self,
        scroller: &mut OldScroller,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        // -KM- 1999/01/29 Convert old style scroller to new.
        if scroller.vertical {
            self.scroll_y_speed = if scroller.up { scroller.speed } else { -scroller.speed };
        }
        if scroller.horizontal {
            self.scroll_x_speed = if scroller.left { scroller.speed } else { -scroller.speed };
        }

        // backwards compat: COUNT=0 means no limit on triggering
        if self.count == 0 {
            self.count = -1;
        }
        if self.hub_exit > 0 {
            self.exit = ExitKind::Hub;
        }

        // check stuff...
        let kind = &mut self.extra_floor.kind;
        if *kind != ExtraFloorKind::NONE {
            // AUTO is no longer needed for extrafloors
            self.automatic = false;

            if kind.contains(ExtraFloorKind::FLOODER.and(ExtraFloorKind::NO_SHADE)) {
                reader.tolerate("FLOODER and NOSHADE tags cannot be used together.")?;
                kind.set(ExtraFloorKind::FLOODER, false);
            }
            if !kind.contains(ExtraFloorKind::PRESENT) {
                reader.tolerate("Extrafloor type missing THIN, THICK or LIQUID.")?;
                *kind = ExtraFloorKind::NONE;
            }
        }
        if let Some(friction) = self.friction.filter(|&friction| friction < 0.05) {
            reader.tolerate(format!(
                "Friction value too low ({friction:.2}), it would prevent all movement."
            ))?;
            self.friction = Some(0.05);
        }
        if let Some(viscosity) = self.viscosity.filter(|&viscosity| viscosity > 0.95) {
            reader.tolerate(format!(
                "Viscosity value too high ({viscosity:.2}), it would prevent all movement."
            ))?;
            self.viscosity = Some(0.95);
        }
        // TODO: check more stuff...
        Ok(())
    }

    // `LinedefClearAll`:
    // 100% safe to delete all the linetypes
}

/// As [`ValueReader::choice`], for messages without a colon.
fn choose<T: Copy>(
    text: &str,
    choices: &[(&str, T)],
    message: &str,
    target: &mut T,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    match find_choice(text, choices) {
        Some(choice) => *target = choice,
        None => reader.tolerate(format!("{message} {text}"))?,
    }
    Ok(())
}

/// Check for scroll types (`DDF_LineGetScroller` and `s_scroll`)
fn set_scroller(
    scroller: &mut OldScroller,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    // Several directions are added up.
    if same_name(text, "UP") {
        scroller.vertical = true;
        scroller.up = true;
    } else if same_name(text, "DOWN") {
        scroller.vertical = true;
    } else if same_name(text, "LEFT") {
        scroller.horizontal = true;
        scroller.left = true;
    } else if same_name(text, "RIGHT") {
        scroller.horizontal = true;
    } else if !same_name(text, "NONE") {
        reader.tolerate(format!("Unknown scroll direction {text}"))?;
    }
    Ok(())
}

/// Get Red/Blue/Yellow (`DDF_LineGetSecurity`)
fn set_keys(keys: &mut Keys, text: &str, reader: &ValueReader) -> Result<(), SourceProblem> {
    let (text, required) = match text.strip_prefix('+') {
        Some(text) => (text, true),
        // -AJA- when there is at least one required key, then the
        // non-required keys don't have any effect.
        None if keys.contains(Keys::STRICTLY_ALL) => return Ok(()),
        None => (text, false),
    };
    match find_choice(text, KEYS) {
        Some(key) => {
            keys.set(key, true);
            if required {
                keys.set(Keys::STRICTLY_ALL, true);
            }
        }
        None => reader.tolerate(format!("Unknown key type {text}"))?,
    }
    Ok(())
}

/// Gets the scroll part flags (`DDF_LineGetScrollPart`).
///
/// -AJA- 1999/07/12: written.
fn set_wall_parts(
    parts: &mut WallParts,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    if same_name(text, "NONE") {
        *parts = WallParts::NONE;
        return Ok(());
    }
    let message = "DDF_LineGetScrollPart: Unknown Part";
    reader.flag(text, WALL_PARTS, message, |flag, on| parts.set(flag, on))
}

/// `slider_commands`
fn set_slider(
    slider: &mut SlidingDoor,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "TYPE" => {
            let message = "DDF_LineGetSlideType: Unknown slider";
            reader.choice(value, SLIDERS, message, &mut slider.kind)?;
        },
        "SPEED" => slider.speed = reader.float(value)?,
        "PAUSE_TIME" => reader.read_time(value, &mut slider.pause_time)?,
        "SEE_THROUGH" => slider.see_through = reader.boolean(value)?,
        "DISTANCE" => slider.distance = reader.percent(value)?,
        "SFX_START" => slider.start_sound = reader.sound_name(value)?,
        "SFX_OPEN" => slider.open_sound = reader.sound_name(value)?,
        "SFX_CLOSE" => slider.close_sound = reader.sound_name(value)?,
        "SFX_STOP" => slider.stop_sound = reader.sound_name(value)?,
    })
}
