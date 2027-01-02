//! Checks that the events are enough for the renderer, the automap, the sound code and
//! the status bar to follow the simulation.

mod common;

use edge_automap::domain::AutomapLevel;
use edge_core::domain::{
    Ammo, AmmoKind, Angle, ArmourKind, ClassSet, ExtendedFlags, ExtraFloorKind, GameEvent,
    HeldWeapon, HyperFlags, Keys, LineId, LineTypeId, MapLineFlags, MobjEvent, MobjId, Plane,
    PlayerId, Position, Powerup, SectorId, SoundFlags, SoundId, SoundRole, SoundSource, State,
    StateId, SubsectorId, SurfaceEvent, ThingFlags, ThingTypeId, WallPart, WeaponId, WeaponLayer,
};
use edge_hud::domain::{HudObject, HudPlayerStore};
use edge_playsim::domain::{Map, MobjStore, Player};
use edge_renderer::domain::{RobjStore, Rworld};
use edge_sfx::domain::SobjStore;

use common::{create, flat, line, sectors, state, thing};

/// A simple generator for random numbers (xorshift).
struct Random(u32);

impl Random {
    fn below(&mut self, limit: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % limit
    }

    fn number(&mut self) -> f32 {
        self.below(1000) as f32 - 500.0
    }
}

fn change_something(
    mobjs: &mut MobjStore,
    id: MobjId,
    states: &[State],
    random: &mut Random,
    events: &mut Vec<GameEvent>,
) {
    let (a, b) = (random.number(), random.number());
    if random.below(40) == 0 {
        return mobjs.remove(id, events);
    }
    let mobj = mobjs.get_mut(id).unwrap();
    match random.below(18) {
        0 => {
            let subsector = SubsectorId(random.below(9) as usize);
            mobj.place(Position::new(a, b, 0.0), subsector, SectorId(0), events);
        }
        1 => mobj.set_z(a, events),
        2 => mobj.set_angle(Angle(random.below(u32::MAX)), events),
        3 => mobj.set_vertical_angle(Angle(random.below(u32::MAX)), events),
        4 => mobj.set_size(a, b, events),
        5 => mobj.set_space(a, b, events),
        6 => {
            let state = random.below(states.len() as u32) as usize;
            mobj.enter_state(StateId(state), &states[state], events);
        }
        7 => mobj.set_tics(random.below(9) as i32, events),
        8 => mobj.set_health(a, events),
        9 => mobj.set_flags(ThingFlags::MISSILE.and(ThingFlags::SOLID), events),
        10 => mobj.set_hyper_flags(HyperFlags::HOVER, events),
        11 => mobj.target_visibility = random.below(2) as f32,
        12 => mobj.set_player(Some(PlayerId(random.below(4) as usize)), events),
        13 => mobj.change_type(ThingTypeId(1), &thing(), false, events),
        14 => mobj.start_sound(SoundId(0), SoundRole::Object, SoundFlags::NONE, events),
        15 => mobj.set_side(ClassSet(random.below(4) as i32), events),
        16 => mobj.set_extended_flags(ExtendedFlags::CROUCHING, events),
        _ => mobj.start_tic(events),
    }
}

fn change_map(map: &mut Map, random: &mut Random, events: &mut Vec<GameEvent>) {
    let sector = SectorId(random.below(4) as usize);
    let plane = if random.below(2) == 0 { Plane::Floor } else { Plane::Ceiling };
    let change = match random.below(5) {
        0 => SurfaceEvent::ImageChanged(Some(flat(["SKY", "FLAT1"][random.below(2) as usize]))),
        1 => SurfaceEvent::TranslucencyChanged(random.below(3) as f32 / 2.0),
        2 => SurfaceEvent::MatrixChanged { x: [random.number(), 0.0], y: [0.0, 1.0] },
        3 => SurfaceEvent::OffsetChanged([random.number(), random.number()]),
        _ => SurfaceEvent::LightSourceChanged(Some(sector)),
    };
    let line = &mut map.lines[random.below(3) as usize];
    match random.below(14) {
        0 => map.sectors[sector].change_surface(plane, change, events),
        1 => map.sectors[sector].set_light(random.below(256) as i32, events),
        2 => map.sectors[sector].set_colourmap(Some("WATER"), events),
        3 => map.sectors[sector].ceiling_scroll = [random.number(), 0.0],
        4 => map.sectors[sector].scroll(events),
        5 | 6 => {
            map.sectors.move_plane(sector, plane, random.number() / 20.0, events);
            map.sectors.move_controlled_floors(sector, events);
        }
        7 => {
            let part = [WallPart::Top, WallPart::Middle, WallPart::Bottom];
            let part = part[random.below(3) as usize];
            line.change_surface(random.below(2) as usize, part, change, events);
        }
        8 => line.set_flags(MapLineFlags::from_bits(random.below(0x2_0000)), events),
        9 => line.set_line_type(Some(LineTypeId(random.below(5) as usize)), events),
        10 => line.set_blocked(random.below(2) == 0, events),
        11 => line.set_opening(random.number(), events),
        12 => line.link_portal(Some(LineId(random.below(3) as usize)), events),
        _ => line.scroll[0].top = [0.0, random.number()],
    }
    for line in &mut map.lines {
        line.scroll_surfaces(events);
    }
}

fn change_player(
    player: &mut Player,
    mobjs: &mut MobjStore,
    states: &[State],
    random: &mut Random,
    events: &mut Vec<GameEvent>,
) {
    let slot = random.below(3) as usize;
    let layer = WeaponLayer::ALL[slot];
    match random.below(20) {
        0 => player.set_health(random.number(), events),
        1 => player.show_effects(mobjs, events),
        2 => {
            let amount = random.below(99) as i32;
            player.set_ammo(AmmoKind::ALL[slot], Ammo { amount, limit: 200 }, events);
        }
        3 => {
            let powerup = Powerup::ALL[random.below(10) as usize];
            player.set_power(powerup, random.below(3) as f32, events);
        }
        4 => player.set_attack_down_count(random.below(140) as i32, events),
        5 => {
            let weapon = HeldWeapon {
                weapon: WeaponId(slot),
                owned: true,
                removing: false,
                clips: [random.below(9) as i32; 2],
            };
            player.set_weapon(slot, Some(weapon), events);
            player.raise_weapon(Some(slot), events);
            player.set_weapon_skin(slot, random.below(10) as i32, events);
        }
        6 => {
            let state = random.below(states.len() as u32) as usize;
            let state = (random.below(4) > 0).then(|| (StateId(state), &states[state]));
            player.enter_weapon_state(layer, state, events);
        }
        7 => player.move_sprite(layer, random.number(), random.number(), events),
        8 => player.set_sprite_tics(layer, random.below(9) as i32, events),
        9 => {
            player.set_armour(ArmourKind::ALL[slot], random.number(), events);
            player.update_total_armour(events);
        }
        10 => player.set_damage_count(random.below(9) as i32, events),
        11 => player.set_bonus_count(random.below(9) as i32, events),
        12 => player.set_eye_height(Some(random.number()), events),
        13 => player.set_keys([Keys::NONE, Keys::BLUE_CARD][random.below(2) as usize], events),
        14 => player.set_air_in_lungs(random.below(700) as i32, events),
        15 => {
            let ids: Vec<MobjId> = mobjs.iter().map(|mobj| mobj.id()).collect();
            let attacker = ids[random.below(ids.len() as u32) as usize];
            player.set_attacker(Some(attacker), events);
        }
        16 => {
            let body = mobjs.get_mut(player.mobj().unwrap()).unwrap();
            body.set_z(random.number(), events);
            body.set_side(ClassSet(random.below(4) as i32), events);
        }
        _ if random.below(20) == 0 => {
            let body = player.mobj();
            player.reborn(events);
            player.set_mobj(body, events);
        }
        _ => {
            player.overlays[layer as usize].target_visibility = random.number();
            player.fade_sprite(layer, events);
        }
    }
}

/// An automap which has not missed anything.
fn new_automap(map: &Map, mobjs: &MobjStore, players: &[Player]) -> AutomapLevel {
    let mut automap = AutomapLevel::default();
    automap.apply(&map.loaded());
    for mobj in mobjs.iter() {
        let event = MobjEvent::Created(mobj.appearance());
        automap.apply(&GameEvent::Mobj { id: mobj.id(), event });
    }
    for player in players {
        let mut events = Vec::new();
        player.join(&mut events);
        automap.apply(&events[0]);
    }
    automap
}

#[test]
fn the_others_follow_the_map_and_the_players() {
    let states = [state(4, None), state(-1, None), state(9, None)];
    let mut random = Random(88172645);
    let mut mobjs = MobjStore::default();
    let (mut rworld, mut hud) = (Rworld::new(flat("SKY")), HudPlayerStore::default());
    let mut automap = AutomapLevel::default();
    let mut players: Vec<Player> =
        (0..3).map(|i| Player::new(PlayerId(i), format!("Player{i}"), i > 0)).collect();

    for _ in 0..30 {
        let heights = [[0.0, 900.0], [0.0, 900.0], [100.0, 120.0], [300.0, 400.0]];
        let mut map = Map { sectors: sectors(&heights), lines: (0..3).map(line).collect() };
        // before the level starts, events are not needed
        let water = ExtraFloorKind::THICK.and(ExtraFloorKind::LIQUID).and(ExtraFloorKind::FLOODER);
        for (i, kind) in [ExtraFloorKind::THICK, water].into_iter().enumerate() {
            let (line, control) = (LineId(i), SectorId(i + 2));
            map.sectors
                .add_extra_floor(SectorId(0), line, control, kind, &mut Vec::new())
                .unwrap();
        }
        map.sectors.flood_extra_floors(SectorId(0), &mut Vec::new());
        let mut events = vec![map.loaded()];
        for player in &mut players {
            // the first level, or a loaded savegame
            player.join(&mut events);
            let body = create(&mut mobjs, &thing(), &mut events);
            player.set_mobj(Some(body), &mut events);
        }

        for _ in 0..200 {
            change_map(&mut map, &mut random, &mut events);
            for player in &mut players {
                player.clear_stale_attacker(&mobjs, &mut events);
                change_player(player, &mut mobjs, &states, &mut random, &mut events);
            }
            let ids: Vec<MobjId> = mobjs.iter().map(|mobj| mobj.id()).collect();
            let is_body = |id| players.iter().any(|player| player.mobj() == Some(id));
            for id in ids.into_iter().filter(|&id| !is_body(id)) {
                change_something(&mut mobjs, id, &states, &mut random, &mut events);
            }
            if random.below(4) == 0 {
                create(&mut mobjs, &thing(), &mut events);
            }
            mobjs.delete_removed(&mut events);
            for event in events.drain(..) {
                rworld.apply(&event, &states);
                automap.apply(&event);
                hud.apply(&event);
            }

            for (sector, seen) in map.sectors.iter().zip(rworld.map.sectors()) {
                assert_eq!(sector.appearance(), &seen.appearance);
            }
            for (line, seen) in map.lines.iter().zip(rworld.map.lines()) {
                assert_eq!(line.appearance(), &seen.appearance);
            }
            for player in &players {
                let appearance = player.appearance();
                assert_eq!(&rworld.players.get(player.id()).unwrap().appearance, appearance);
                let seen = hud.get(player.id()).unwrap();
                assert_eq!(&seen.appearance, appearance);
                let object = |id: Option<MobjId>| {
                    mobjs.get(id?).map(|mobj| HudObject::new(&mobj.appearance()))
                };
                assert_eq!(seen.body, object(player.mobj()));
                assert_eq!(seen.attacker, object(player.attacker()));
            }
            assert_eq!(automap, new_automap(&map, &mobjs, &players));
        }
    }
}

#[test]
fn the_renderer_and_the_sounds_follow_the_simulation() {
    let states = [state(4, None), state(-1, None), state(9, None)];
    let (mut mobjs, mut robjs, mut sobjs) =
        (MobjStore::default(), RobjStore::default(), SobjStore::default());
    let mut random = Random(2463534242);
    let mut sounds_checked = 0;

    for _ in 0..3000 {
        let mut events = Vec::new();
        if random.below(4) == 0 {
            create(&mut mobjs, &thing(), &mut events);
        }
        let ids: Vec<MobjId> = mobjs.iter().map(|mobj| mobj.id()).collect();
        for id in ids {
            change_something(&mut mobjs, id, &states, &mut random, &mut events);
        }
        mobjs.delete_removed(&mut events);

        for event in &events {
            robjs.apply(event, &states);
            sobjs.apply(event, PlayerId(0));
        }

        assert_eq!(robjs.iter().count(), mobjs.iter().count());
        for mobj in mobjs.iter() {
            assert_eq!(robjs.get(mobj.id()).unwrap().appearance, mobj.appearance());
        }
        for sobj in sobjs.iter() {
            let SoundSource::Mobj(id) = sobj.source else { panic!() };
            assert_eq!(sobj.position, Some(mobjs.get(id).unwrap().position()));
            sounds_checked += 1;
        }
    }
    assert!(sounds_checked > 1000);
}

#[test]
fn both_parts_of_a_savegame_fit_together() {
    let states = [state(4, None), state(-1, None), state(9, None)];
    let mut random = Random(521288629);
    let mut mobjs = MobjStore::default();
    let mut rworld = Rworld::new(flat("SKY"));
    for _ in 0..500 {
        let mut events = Vec::new();
        create(&mut mobjs, &thing(), &mut events);
        let ids: Vec<MobjId> = mobjs.iter().map(|mobj| mobj.id()).collect();
        for id in ids {
            change_something(&mut mobjs, id, &states, &mut random, &mut events);
        }
        mobjs.delete_removed(&mut events);
        for event in &events {
            rworld.apply(event, &states);
        }

        // from here on, the loaded game continues instead of the old one
        let state = rworld.state();
        mobjs = MobjStore::restore(mobjs.saved()).unwrap();
        rworld = Rworld::new(flat("SKY"));
        for event in mobjs.loaded() {
            rworld.apply(&event, &states);
        }
        rworld.restore(&state).unwrap();
        assert_eq!(rworld.state(), state);
    }
}
