use edge_core::domain::{
    Attack, Definitions, Image, ImageFormat, ImageKind, ImageNamespace, ImageSpecial, State,
    StateId, ThingFlags, ThingType,
};
use edge_parse::domain::{leading_integer, same_name};
use log::warn;

use super::def_completion_service::DefCompletionService;
use crate::domain::DefError;

/// Looks up every name once.  In C++, the definitions then have pointers to each
/// other.  Here they keep the names.
pub struct CheckingDefCompletionService {
    is_lax: bool,
}

impl CheckingDefCompletionService {
    /// With `is_lax` (`lax_errors`, the option `-lax`), an unknown thing is no
    /// mistake.  The name stays, and who looks for it must use a thing with the
    /// default values.
    pub fn new(is_lax: bool) -> CheckingDefCompletionService {
        CheckingDefCompletionService { is_lax }
    }

    /// Finds the last thing with this name (`mobjtype_container_c::Lookup`).
    /// Returns `None` only in lax mode.
    fn find_thing<'a>(
        &self,
        things: &'a [ThingType],
        name: &str,
        entry: impl Fn() -> String,
    ) -> Result<Option<&'a ThingType>, DefError> {
        let found = things
            .iter()
            .rev()
            .find(|thing| same_name(&thing.name, name));
        if found.is_none() && !self.is_lax {
            let message = format!("Unknown thing type: {name}");
            return Err(DefError::Reference {
                message,
                entry: entry(),
            });
        }
        Ok(found)
    }

    /// `DDF_MobjCleanUp`
    fn complete_things(&self, things: &mut [ThingType]) -> Result<(), DefError> {
        // lookup references
        for thing in things.iter_mut() {
            if thing.blood.is_empty() {
                thing.blood = "BLOOD".to_owned();
            }
            if thing.respawn_effect.is_empty() {
                let is_item = thing.flags.contains(ThingFlags::SPECIAL);
                let effect = if is_item {
                    "ITEM_RESPAWN"
                } else {
                    "RESPAWN_FLASH"
                };
                thing.respawn_effect = effect.to_owned();
            }
        }
        for thing in &*things {
            let entry = || format!("[{}]  (things.ddf)", thing.name);
            let names = [
                &thing.drop_item,
                &thing.blood,
                &thing.respawn_effect,
                &thing.spit_spot,
            ];
            for name in names.into_iter().filter(|name| !name.is_empty()) {
                self.find_thing(things, name, entry)?;
            }
        }
        Ok(())
    }

    /// `DDF_AttackCleanUp`
    fn complete_attack(
        &self,
        attack: &mut Attack,
        things: &[ThingType],
        states: &[State],
    ) -> Result<(), DefError> {
        let shown_name = format!("[{}]  (attacks.ddf)", attack.name);
        let entry = || shown_name.clone();

        // lookup thing references
        if !attack.puff.is_empty() {
            self.find_thing(things, &attack.puff, entry)?;
        }
        if attack.spawned_object.is_empty() {
            return Ok(());
        }
        let Some(spawned) = self.find_thing(things, &attack.spawned_object, entry)? else {
            return Ok(());
        };
        attack.initial_state = if attack.spawned_state.is_empty() {
            spawned.spawn_state
        } else {
            let state =
                find_director(spawned, &attack.spawned_state, states).map_err(|message| {
                    DefError::Reference {
                        message,
                        entry: entry(),
                    }
                })?;
            Some(state)
        };
        Ok(())
    }
}

impl DefCompletionService for CheckingDefCompletionService {
    fn complete(&self, definitions: &mut Definitions) -> Result<(), DefError> {
        if definitions.languages.names().is_empty() {
            return Err(DefError::Missing("Missing languages !"));
        }
        add_essential_images(&mut definitions.images);
        if definitions.fonts.is_empty() {
            return Err(DefError::Missing("There are no fonts defined in DDF !"));
        }
        check_styles(definitions)?;
        self.complete_things(&mut definitions.things)?;
        for attack in &mut definitions.attacks {
            self.complete_attack(attack, &definitions.things, &definitions.states)?;
        }
        for line in &definitions.lines {
            let entry = || format!("[{}]  (lines.ddf)", line.number);
            let effects = [&line.teleport.in_effect, &line.teleport.out_effect];
            for name in effects.into_iter().filter(|name| !name.is_empty()) {
                self.find_thing(&definitions.things, name, entry)?;
            }
        }
        if definitions.games.is_empty() {
            return Err(DefError::Missing("There are no games defined in DDF !"));
        }
        check_levels(definitions)
    }
}

/// `AddEssentialImages`
///
/// -AJA- this is a hack, these really should just be added to
///       our standard IMAGES.DDF file.  However some Mods use
///       standalone DDF and in that case these essential images
///       would never get loaded.
fn add_essential_images(images: &mut Vec<Image>) {
    let smooth = ImageSpecial::CLAMP
        .and(ImageSpecial::SMOOTH)
        .and(ImageSpecial::NO_MIP);
    let sharp = ImageSpecial::NO_SMOOTH.and(ImageSpecial::NO_MIP);
    let essential = [
        ("DLIGHT_EXP", ImageNamespace::Graphic, "DLITEXPN", smooth),
        ("FUZZ_MAP", ImageNamespace::Texture, "FUZZMAP8", sharp),
        ("CON_FONT_2", ImageNamespace::Graphic, "CONFONT2", smooth),
    ];
    for (name, namespace, lump, special) in essential {
        if images
            .iter()
            .any(|i| same_name(&i.name, name) && i.namespace == namespace)
        {
            continue;
        }
        let mut image = Image::new(name.to_owned(), namespace);
        image.info = lump.to_owned();
        image.kind = ImageKind::Lump;
        image.format = ImageFormat::Png;
        image.special = special;
        images.push(image);
    }
}

/// `DDF_StyleCleanUp`
fn check_styles(definitions: &Definitions) -> Result<(), DefError> {
    if definitions.styles.is_empty() {
        return Err(DefError::Missing("There are no styles defined in DDF !"));
    }
    let default = definitions
        .styles
        .iter()
        .rev()
        .find(|style| same_name(&style.name, "DEFAULT"));
    let Some(default) = default else {
        return Err(DefError::Missing(
            "Styles.ddf is missing the [DEFAULT] style.",
        ));
    };
    if default.text.font.is_none() {
        warn!("The [DEFAULT] style is missing TEXT.FONT");
    }
    Ok(())
}

/// `DDF_LevelCleanUp`
///
/// C++ never warned about an unknown episode, see number 19 in
/// `docs/observed-bugs.md`.
fn check_levels(definitions: &Definitions) -> Result<(), DefError> {
    if definitions.levels.is_empty() {
        return Err(DefError::Missing("There are no levels defined in DDF !"));
    }
    // lookup episodes
    for level in definitions.levels.iter().rev() {
        let episode = level.episode.as_deref().unwrap_or_default();
        if !definitions
            .games
            .iter()
            .any(|game| same_name(&game.name, episode))
        {
            warn!(
                "Cannot find episode '{episode}' for map entry [{}]",
                level.name
            );
        }
    }
    Ok(())
}

/// Finds the state for `LABEL` or `LABEL:NUMBER`, where 1 is the state with the
/// label (`DDF_MainLookupDirector`).
fn find_director(thing: &ThingType, text: &str, states: &[State]) -> Result<StateId, String> {
    let (label, number) = text.split_once(':').unwrap_or((text, "1"));
    if label.is_empty() {
        return Err(format!("Bad Director `{text}' : Nothing after divide"));
    }
    let has_label = |id: StateId, wanted: &str| {
        states[id.0]
            .label
            .as_ref()
            .is_some_and(|label| same_name(label, wanted))
    };
    let mut state = thing.states.find_label(label, has_label);
    // compatibility hack:
    let mut missing = label;
    if state.is_none() && same_name(label, "IDLE") {
        missing = "SPAWN";
        state = thing.states.find_label(missing, has_label);
    }
    let state =
        state.ok_or_else(|| format!("Unknown label '{missing}' (object has no such frames)."))?;

    // C++ has "FIXME: check for overflow" here, and reads past the last state.
    let offset = usize::try_from(leading_integer(number, 10)).unwrap_or(0);
    let state = StateId(state.0 + offset.saturating_sub(1));
    if state.0 >= states.len() {
        return Err(format!(
            "Bad Director `{text}' : there are not so many states"
        ));
    }
    Ok(state)
}
