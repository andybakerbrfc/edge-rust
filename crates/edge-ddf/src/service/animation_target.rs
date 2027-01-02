use edge_core::domain::{Animation, AnimationKind, Definitions};
use edge_parse::domain::{SourceProblem, find_choice, same_name};

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

impl EntryTarget for Animation {
    const FILE: &str = "anims.ddf";
    const LABEL: &str = "animdef";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Animation> {
        &mut definitions.animations
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Animation, SourceProblem> {
        let name = reader.name_or(name, "New anim entry is missing a name!", "ANIM_WITH_NO_NAME")?;
        Ok(Animation::new(name))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Animation], new: &Animation) -> Option<usize> {
        models.iter().position(|model| same_name(&model.name, &new.name))
    }

    fn reset(&mut self, new: Animation) {
        *self = Animation { name: std::mem::take(&mut self.name), ..new };
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "TYPE" => self.kind = animation_kind(value, reader)?,
            "SEQUENCE" => self.sequence.push(value.to_owned()),
            // -KM- 1998/09/27 Use DDF_MainGetTime for getting tics
            "SPEED" => reader.read_time(value, &mut self.speed)?,
            // -ACB- 1998/08/10 Use DDF_MainGetLumpName for getting the..lump name.
            "FIRST" => self.first = reader.lump_name(value)?,
            "LAST" => self.last = reader.lump_name(value)?,
        })
    }

    fn finish(
        &mut self,
        _notes: &mut (),
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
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
    match find_choice(text, &kinds) {
        Some(kind) => Ok(kind),
        None => {
            reader.tolerate(format!("Unknown animation type: {text}"))?;
            Ok(AnimationKind::Flat)
        }
    }
}
