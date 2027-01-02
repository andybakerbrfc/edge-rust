use std::collections::BTreeMap;

use edge_bsp::domain::Seg;
use edge_core::domain::{
    ExtraFloorStore, GameEvent, LineEvent, MapLineFlags, MobjEvent, MobjId, Plane, PlayerEvent,
    PlayerId, Powerup, SectorAppearance, SectorEvent,
};

use crate::domain::{AutomapColour, AutomapObject, AutomapOptions};

/// What the automap needs to know of the level, its objects and the players.
///
/// It does not know which lines were seen, see [`AutomapLevel::line_colour`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutomapLevel {
    sectors: Vec<AutomapSector>,
    lines: Vec<MapLineFlags>,
    objects: BTreeMap<MobjId, AutomapObject>,
    players: BTreeMap<PlayerId, AutomapPlayer>,
}

/// Part of `sector_t`
#[derive(Clone, Debug, PartialEq)]
struct AutomapSector {
    tag: i32,
    floor: f32,
    ceiling: f32,
    /// The bottom and the top of each solid extrafloor.
    solid: Vec<[f32; 2]>,
    /// The number of all extrafloors, with liquids (`exfloor_used`).
    extra_floor_count: usize,
}

/// Part of `player_t`
#[derive(Clone, Debug, Default, PartialEq)]
struct AutomapPlayer {
    mobj: Option<MobjId>,
    /// Has [`Powerup::AllMap`].
    all_map: bool,
}

impl AutomapSector {
    fn new(appearance: &SectorAppearance) -> AutomapSector {
        let mut sector = AutomapSector {
            tag: appearance.tag,
            floor: appearance.floor_height,
            ceiling: appearance.ceiling_height,
            solid: Vec::new(),
            extra_floor_count: 0,
        };
        sector.set_extra_floors(&appearance.extra_floors);
        sector
    }

    fn set_extra_floors(&mut self, floors: &ExtraFloorStore) {
        self.solid = floors.solid.iter().map(|floor| [floor.bottom, floor.top]).collect();
        self.extra_floor_count = floors.solid.len() + floors.liquid.len();
    }

    /// Checks whether the two sectors' regions are similiar.  If they are
    /// different enough, a line will be drawn on the automap.
    /// (`CheckSimiliarRegions`)
    ///
    /// -AJA- 1999/12/07: written.
    fn is_similar(&self, other: &AutomapSector) -> bool {
        // Note: doesn't worry about liquids
        self.tag == other.tag || self.solid == other.solid
    }
}

impl AutomapLevel {
    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.
    pub fn apply(&mut self, event: &GameEvent) {
        match event {
            GameEvent::MapLoaded { sectors, lines } => {
                self.sectors = sectors.iter().map(AutomapSector::new).collect();
                self.lines = lines.iter().map(|line| line.flags).collect();
            }
            GameEvent::Sector { id, event } => {
                let sector = &mut self.sectors[id.0];
                match event {
                    SectorEvent::HeightChanged { plane: Plane::Floor, height } => {
                        sector.floor = *height;
                    }
                    SectorEvent::HeightChanged { plane: Plane::Ceiling, height } => {
                        sector.ceiling = *height;
                    }
                    SectorEvent::ExtraFloorsChanged(floors) => sector.set_extra_floors(floors),
                    _ => {}
                }
            }
            GameEvent::Line { id, event } => {
                if let LineEvent::FlagsChanged(flags) = event {
                    self.lines[id.0] = *flags;
                }
            }
            GameEvent::Mobj { id, event } => match event {
                MobjEvent::Created(appearance) => {
                    self.objects.insert(*id, AutomapObject::new(appearance));
                }
                MobjEvent::Removed => {
                    self.objects.remove(id);
                }
                _ => {
                    if let Some(object) = self.objects.get_mut(id) {
                        object.apply(event);
                    }
                }
            },
            GameEvent::Player { id, event } => match event {
                PlayerEvent::Joined(appearance) => {
                    let all_map = appearance.power(Powerup::AllMap) != 0.0;
                    self.players.insert(*id, AutomapPlayer { mobj: appearance.mobj, all_map });
                }
                PlayerEvent::MobjChanged(mobj) => {
                    if let Some(player) = self.players.get_mut(id) {
                        player.mobj = *mobj;
                    }
                }
                PlayerEvent::PowerChanged { powerup: Powerup::AllMap, amount } => {
                    if let Some(player) = self.players.get_mut(id) {
                        player.all_map = *amount != 0.0;
                    }
                }
                PlayerEvent::Removed => {
                    self.players.remove(id);
                }
                _ => {}
            },
            GameEvent::Sound(_) => {}
        }
    }

    pub fn object(&self, id: MobjId) -> Option<&AutomapObject> {
        self.objects.get(&id)
    }

    /// The player who controls this object, which is then drawn as an arrow.
    pub fn player_of(&self, id: MobjId) -> Option<PlayerId> {
        let player = self.object(id)?.player?;
        (self.players.get(&player)?.mobj == Some(id)).then_some(player)
    }

    /// The colour of an object, or `None` if it is not shown (part of
    /// `AM_WalkThing`).
    ///
    /// In network games, players have their own colours instead.
    pub fn object_colour(&self, id: MobjId, options: &AutomapOptions) -> Option<AutomapColour> {
        if self.player_of(id).is_some() {
            return Some(AutomapColour::Player);
        }
        self.object(id).filter(|_| options.things).map(AutomapObject::colour)
    }

    /// The colour of a seg, or `None` if it is not shown (`AM_WalkSeg`).
    ///
    /// `seen` is true if the player has seen the line.  Only the renderer knows this.
    /// `focus` is the object in the centre of the automap.
    ///
    /// -AJA- This is now *lineseg* based, not linedef.
    pub fn line_colour(
        &self,
        seg: &Seg,
        seen: bool,
        options: &AutomapOptions,
        focus: MobjId,
    ) -> Option<AutomapColour> {
        // only draw segs on the _right_ side of linedefs
        let wall = seg.wall.filter(|wall| wall.side == 0)?;
        let flags = self.lines[wall.line.0];
        let hidden = flags.contains(MapLineFlags::DONT_DRAW);

        if !seen && !options.walls {
            let player = self.object(focus).and_then(|object| object.player)?;
            let all_map = self.players.get(&player).is_some_and(|player| player.all_map);
            return ((options.all_map || all_map) && !hidden).then_some(AutomapColour::Allmap);
        }
        if hidden && !options.walls {
            return None;
        }
        let Some(back) = seg.back_sector else { return Some(AutomapColour::Wall) };
        let (front, back) = (&self.sectors[seg.front_sector.0], &self.sectors[back.0]);

        if flags.contains(MapLineFlags::SECRET) {
            // secret door
            Some(if options.walls { AutomapColour::Secret } else { AutomapColour::Wall })
        } else if back.floor != front.floor {
            // floor level change
            let difference = (back.floor - front.floor).abs();
            Some(if difference > 24.0 { AutomapColour::Ledge } else { AutomapColour::Step })
        } else if back.ceiling != front.ceiling {
            // ceiling level change
            Some(AutomapColour::Ceiling)
        } else if front.extra_floor_count != back.extra_floor_count
            || (front.extra_floor_count > 0 && !front.is_similar(back))
        {
            // -AJA- 1999/10/09: extra floor change.
            Some(AutomapColour::Ledge)
        } else {
            options.walls.then_some(AutomapColour::Allmap)
        }
    }
}
