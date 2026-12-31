use edge_core::domain::{Animation, AnimationKind};
use edge_parse::domain::{SourceProblem, same_name};

use crate::service::entry_target::EntryTarget;
use crate::service::value_reader::ValueReader;

impl EntryTarget for Animation {
    const FILE: &str = "anims.ddf";
    const LABEL: &str = "animdef";
    const FIELDS: &[&str] = &["TYPE", "SEQUENCE", "SPEED", "FIRST", "LAST"];

    fn with_name(name: &str, reader: &ValueReader) -> Result<Animation, SourceProblem> {
        if name.is_empty() {
            reader.tolerate("New anim entry is missing a name!")?;
            return Ok(Animation::new("ANIM_WITH_NO_NAME".to_owned()));
        }
        Ok(Animation::new(name.to_owned()))
    }

    fn is_same(&self, other: &Animation) -> bool {
        same_name(&self.name, &other.name)
    }

    fn reset(&mut self) {
        *self = Animation::new(std::mem::take(&mut self.name));
    }

    fn set(
        &mut self,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        match field {
            "TYPE" => self.kind = animation_kind(value, reader)?,
            "SEQUENCE" => self.sequence.push(value.to_owned()),
            // -KM- 1998/09/27 Use DDF_MainGetTime for getting tics
            "SPEED" => self.speed = reader.time(value)?.unwrap_or(self.speed),
            // -ACB- 1998/08/10 Use DDF_MainGetLumpName for getting the..lump name.
            "FIRST" => self.first = reader.lump_name(value)?,
            "LAST" => self.last = reader.lump_name(value)?,
            _ => unreachable!("{field} is not in FIELDS"),
        }
        Ok(())
    }

    fn finish(&mut self, reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.speed <= 0 {
            reader.tolerate(format!("Bad TICS value for anim: {}", self.speed))?;
            self.speed = 8;
        }
        if self.sequence.is_empty() {
            if self.first.is_empty() || self.last.is_empty() {
                return Err(reader.problem("Missing animation sequence."));
            }
            if self.kind == AnimationKind::Graphic {
                let message = "TYPE=GRAPHIC animations must use the SEQUENCE command.";
                return Err(reader.problem(message));
            }
        }
        Ok(())
    }
}

/// `DDF_AnimGetType`
fn animation_kind(text: &str, reader: &ValueReader) -> Result<AnimationKind, SourceProblem> {
    let kinds = [
        ("FLAT", AnimationKind::Flat),
        ("TEXTURE", AnimationKind::Texture),
        ("GRAPHIC", AnimationKind::Graphic),
    ];
    match kinds.into_iter().find(|(name, _)| same_name(name, text)) {
        Some((_, kind)) => Ok(kind),
        None => {
            reader.tolerate(format!("Unknown animation type: {text}"))?;
            Ok(AnimationKind::Flat)
        }
    }
}
