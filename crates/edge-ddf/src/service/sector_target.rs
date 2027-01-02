// Sector Setup and Parser Code
//
// -KM- 1998/09/27 Written.

use edge_core::domain::{Definitions, SectorFlags, SectorType};
use edge_parse::domain::{FlagName, SourceProblem, leading_integer};

use crate::service::damage_fields::set_damage;
use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::plane_fields::{set_exit, set_light_kind, set_plane};
use crate::service::value_reader::ValueReader;

/// `sector_specials`
const SPECIALS: &[FlagName<SectorFlags>] = &[
    FlagName("WHOLE_REGION", SectorFlags::WHOLE_REGION, true),
    FlagName("PROPORTIONAL", SectorFlags::PROPORTIONAL, true),
    FlagName("PUSH_ALL", SectorFlags::PUSH_ALL, true),
    FlagName("PUSH_CONSTANT", SectorFlags::PUSH_CONSTANT, true),
    FlagName("AIRLESS", SectorFlags::AIRLESS, true),
    FlagName("SWIM", SectorFlags::SWIMMING, true),
];

impl EntryTarget for SectorType {
    const FILE: &str = "sectors.ddf";
    const LABEL: &str = "sectortype";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<SectorType> {
        &mut definitions.sectors
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<SectorType, SourceProblem> {
        let number = leading_integer(name, 10).max(0);
        if number == 0 {
            let message = format!("Bad sectortype number in sectors.ddf: {name}");
            return Err(reader.problem(message));
        }
        Ok(SectorType::new(number))
    }

    fn shown_name(&self, entry_name: &str) -> String {
        entry_name.to_owned()
    }

    fn find(models: &[SectorType], new: &SectorType) -> Option<usize> {
        models.iter().rposition(|sector| sector.number == new.number)
    }

    fn reset(&mut self, new: SectorType) {
        *self = new;
    }

    fn set(
        &mut self,
        _notes: &mut (),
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
        if let Some(field) = field_of_group(field, "DAMAGE") {
            return set_damage(&mut self.damage, field, value, reader);
        }
        match_field!(field, {
            "TEMPLATE" => {
                let number = leading_integer(value, 10).max(0);
                if number == 0 {
                    let message = format!("Bad sectortype number for template: {value}");
                    return Err(reader.problem(message));
                }
                let sectors = &reader.definitions().sectors;
                let found = sectors.iter().rposition(|sector| sector.number == number);
                let message = format!("Unknown sector template: '{value}'");
                let other = reader.template(sectors, found, message)?;
                *self = SectorType { number: self.number, ..other.clone() };
            },
            // backwards compatibility...
            "CRUSH" | "CRUSH_DAMAGE" => {
                // `DDF_SectMakeCrush`
                self.floor.crush_damage = 10;
                self.ceiling.crush_damage = 10;
            },

            "SECRET" => self.secret = reader.boolean(value)?,
            "HUB" => self.hub = reader.boolean(value)?,
            // Gets the sector specials.
            "SPECIAL" => {
                let set = |flag, on| self.special.set(flag, on);
                reader.flag(value, SPECIALS, "Unknown sector special", set)?;
            },
            "LIGHT_TYPE" => set_light_kind(&mut self.light.kind, value, reader)?,
            "LIGHT_LEVEL" => reader.read_integer(value, &mut self.light.level)?,
            "LIGHT_DARKTIME" => reader.read_time(value, &mut self.light.dark_time)?,
            "LIGHT_BRIGHTTIME" => reader.read_time(value, &mut self.light.bright_time)?,
            "LIGHT_CHANCE" => self.light.chance = reader.percent(value)?,
            "LIGHT_SYNC" => reader.read_time(value, &mut self.light.sync)?,
            "LIGHT_STEP" => reader.read_integer(value, &mut self.light.step)?,
            "EXIT" => set_exit(&mut self.exit, value, reader)?,
            "USE_COLOURMAP" => self.colourmap = Some(reader.colourmap_name(value)?),
            "GRAVITY" => self.gravity = reader.float(value)?,
            "FRICTION" => self.friction = reader.float(value)?,
            "VISCOSITY" => self.viscosity = reader.float(value)?,
            "DRAG" => self.drag = reader.float(value)?,
            "AMBIENT_SOUND" => self.ambient_sound = reader.sound_name(value)?,
            "SPLASH_SOUND" => self.splash_sound = reader.sound_name(value)?,
            "WHEN_APPEAR" => self.when_appear = reader.when_appear(value)?,
            "PUSH_ANGLE" => self.push_angle = reader.angle(value)?,
            "PUSH_SPEED" => self.push_speed = reader.float(value)?,
            "PUSH_ZSPEED" => self.push_z_speed = reader.float(value)?,
            // -AJA- backwards compatibility cruft...
            "DAMAGE" => self.damage.nominal = reader.float(value)?,
            "DAMAGETIME" => reader.read_time(value, &mut self.damage.delay)?,
        })
    }

    // `SectorFinishEntry` had no code:
    // TODO: check stuff

    // `SectorClearAll`:
    // 100% safe to delete all sector types
}
