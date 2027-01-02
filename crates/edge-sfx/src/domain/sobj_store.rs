use std::collections::BTreeMap;

use edge_core::domain::{GameEvent, MobjEvent, PlayerId, SoundEvent, SoundSource};

use crate::domain::{Sobj, SobjSound, SoundCategory};

/// Everything that makes a sound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SobjStore {
    sobjs: BTreeMap<SoundSource, Sobj>,
}

impl SobjStore {
    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.  `displayed` is the player whose view is on the screen.
    ///
    /// The removal of a map object does not stop its sounds.  The simulation sends
    /// [`SoundEvent::Stopped`] about three seconds later:
    ///
    /// (...) any sound will continue playing despite
    /// the fact the missile has been removed: This is only done due to the
    /// fact that a missile in reality would continue flying through a sky and
    /// you should still be able to hear it.
    pub fn apply(&mut self, event: &GameEvent, displayed: PlayerId) {
        match event {
            GameEvent::Mobj { id, event } => {
                let sobj = self.sobjs.get_mut(&SoundSource::Mobj(*id));
                let Some(old) = sobj.and_then(|sobj| sobj.position.as_mut()) else { return };
                match event {
                    MobjEvent::Moved { position, .. } => *old = *position,
                    MobjEvent::ZChanged(z) => old.z = *z,
                    _ => {}
                }
            }
            // Sectors do not move, so the position of their sounds stays the same.
            GameEvent::MapLoaded { .. }
            | GameEvent::Sector { .. }
            | GameEvent::Line { .. }
            | GameEvent::Player { .. } => {}
            GameEvent::Sound(SoundEvent::Started(start)) => {
                let category = SoundCategory::of(start.role, displayed);
                let (source, position) = match start.own_source {
                    Some((source, position)) if !category.is_positional() => {
                        (source, Some(position))
                    }
                    _ => (start.source, start.position),
                };
                let sobj = self.sobjs.entry(source).or_insert_with(|| Sobj {
                    source,
                    position,
                    sounds: Vec::new(),
                });
                sobj.position = position;
                sobj.sounds.push(SobjSound {
                    sound: start.sound,
                    category,
                    flags: start.flags,
                });
            }
            GameEvent::Sound(SoundEvent::Stopped(source)) => {
                self.sobjs.remove(source);
            }
            GameEvent::Sound(SoundEvent::LevelStopped) => {
                self.retain_sounds(|_, sound| sound.category == SoundCategory::Interface);
            }
        }
    }

    /// Forgets the sounds for which `keep` is false, such as those which have
    /// ended, and the objects which no longer make a sound.
    pub fn retain_sounds(&mut self, mut keep: impl FnMut(SoundSource, &SobjSound) -> bool) {
        self.sobjs.retain(|&source, sobj| {
            sobj.sounds.retain(|sound| keep(source, sound));
            !sobj.sounds.is_empty()
        });
    }

    pub fn get(&self, source: SoundSource) -> Option<&Sobj> {
        self.sobjs.get(&source)
    }

    /// All sound objects, in no special order.
    pub fn iter(&self) -> impl Iterator<Item = &Sobj> {
        self.sobjs.values()
    }
}
