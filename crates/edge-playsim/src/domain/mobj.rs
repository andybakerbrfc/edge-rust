use edge_core::domain::{
    Angle, AttackId, ClassSet, Colour, DynamicLightKind, ExtendedFlags, GameEvent, HyperFlags,
    LineId, MobjAppearance, MobjEvent, MobjId, PlayerId, Position, RadScriptId, RenderFlags,
    SectorId, SoundEvent, SoundFlags, SoundId, SoundRole, SoundSource, SoundStart, State, StateId,
    SubsectorId, ThingFlags, ThingType, ThingTypeId,
};

use crate::domain::{MoveDirection, SpawnPoint};

/// A map object: everything in the level that is not part of the map, such as
/// players, monsters, items and projectiles (`mobj_t`).
///
/// It has only what the simulation needs.  Two kinds of fields:
///
/// - **Public fields** are used only by the simulation.
/// - **Private fields** are also needed to draw the object.  They can only be
///   changed with methods which add a [`GameEvent`].  This way, no change can be
///   forgotten.
///
/// The fields of `mobj_t` which are not here are listed in
/// `docs/data-structures.md`.
//
// NOTES: mobj_t
//
// mobj_ts are used to tell the refresh where to draw an image,
// tell the world simulation when objects are contacted,
// and tell the sound driver how to position a sound.
//
// (In Rust, these are three structures: Robj, Mobj and Sobj.)
//
// The refresh uses the next and prev links to follow
// lists of things in sectors as they are being drawn.
// The sprite, frame, and angle elements determine which patch_t
// is used to draw the sprite if it is visible.
// The sprite and frame values are allmost always set
// from state_t structures.
//
// The statescr.exe utility generates the states.h and states.c
// files that contain the sprite/frame numbers from the
// statescr.txt source file.
//
// The xyz origin point represents a point at the bottom middle
// of the sprite (between the feet of a biped).
// This is the default origin position for patch_ts grabbed
// with lumpy.exe.
// A walking creature will have its z equal to the floor
// it is standing on.
//
// The sound code uses the x,y, and subsector fields
// to do stereo positioning of any sound effited by the mobj_t.
//
// The play simulation uses the blocklinks, x,y,z, radius, height
// to determine when mobj_ts are touching each other,
// touching lines in the map, or hit by trace lines (gunshots,
// lines of sight, etc).
// The mobj_t->flags element has various bit flags
// used by the simulation.
//
// Every mobj_t is linked into a single sector
// based on its origin coordinates.
// The subsector_t is found with R_PointInSubsector(x,y),
// and the sector_t can be found with subsector->sector.
// The sector links are only used by the rendering code,
// the play simulation does not care about them at all.
//
// (The last sentence is not true for EDGE: p_forces.cc, p_maputl.cc and
// p_telept.cc use them.)
//
// Any mobj_t that needs to be acted upon by something else
// in the play world (block movement, be shot, etc) will also
// need to be linked into the blockmap.
// If the thing has the MF_NOBLOCK flag set, it will not use
// the block links. It can still interact with other things,
// but only as the instigator (missiles will run into other
// things, but nothing can run into a missile).
// Each block in the grid is 128*128 units, and knows about
// every line_t that it contains a piece of, and every
// interactable mobj_t that has its origin contained.
//
// A valid mobj_t is a mobj_t that has the proper subsector_t
// filled in for its xy coordinates and is linked into the
// sector from which the subsector was made, or has the
// MF_NOSECTOR flag set (the subsector_t needs to be valid
// even if MF_NOSECTOR is set), and is linked into a blockmap
// block or has the MF_NOBLOCKMAP flag set.
// Links should only be modified by the P_[Un]SetThingPosition()
// functions.
// Do not change the MF_NO? flags while a thing is valid.
//
// Any questions?
//
#[derive(Clone, Debug, PartialEq)]
pub struct Mobj {
    id: MobjId,
    /// The object is no longer in the level, but others may still refer to it
    /// (`mobj_t::isRemoved`).
    removed: bool,

    // ---- Also needed by the renderer ----
    thing_type: ThingTypeId,
    position: Position,
    /// current subsector
    subsector: SubsectorId,
    /// orientation
    angle: Angle,
    /// looking up or down
    vertical_angle: Angle,
    // For movement checking.
    radius: f32,
    height: f32,
    // The closest interval over all contacted Sectors.
    floor: f32,
    ceiling: f32,
    /// Thing's health level
    health: f32,
    state: Option<StateId>,
    /// state tic counter
    tics: i32,
    // flags (Old and New)
    flags: ThingFlags,
    extended_flags: ExtendedFlags,
    hyper_flags: HyperFlags,
    /// current visibility
    visibility: f32,
    /// Additional info record for player avatars only.
    player: Option<PlayerId>,

    // ---- Used only by the simulation ----
    /// Momentum, used to update position.
    pub momentum: [f32; 3],
    /// properties from extrafloor the thing is in
    ///
    /// The sector they belong to: that of the object, or the control sector of the
    /// extrafloor.
    pub properties: SectorId,
    pub dropoff: f32,
    /// This is the current speed of the object.
    /// if fastparm, it is already calculated.
    pub speed: f32,
    pub fuse: i32,
    pub tic_skip: i32,
    pub next_state: Option<StateId>,
    /// tag ID (for special operations)
    pub tag: i32,
    /// Movement direction, movement generation (zig-zagging).
    pub move_direction: MoveDirection,
    /// when 0, select a new dir
    pub move_count: i32,
    /// Reaction time: if non 0, don't attack yet.
    /// Used by player to freeze a bit after teleporting.
    pub reaction_time: i32,
    /// If >0, the target will be chased
    /// no matter what (even if shot)
    pub threshold: i32,
    /// Player number last looked for.
    pub last_look: usize,
    /// For respawning.
    pub spawn_point: SpawnPoint,
    pub original_height: f32,
    /// target visibility
    pub target_visibility: f32,
    /// current attack to be made
    pub current_attack: Option<AttackId>,
    /// spread count for Ordered spreaders
    pub spread_count: i32,

    // -ES- 1999/10/25 Reference Count. DO NOT TOUCH.
    // All the following mobj references should be set only
    // through P_MobjSetX, where X is the field name. This is useful because
    // it sets the pointer to NULL if the mobj is removed, this protects us
    // from a crash.
    //
    // There is no reference count in Rust.  A `MobjId` of a deleted object finds
    // nothing, so these can be set directly.
    /// source of the mobj, used for projectiles (i.e. the shooter)
    pub source: Option<MobjId>,
    /// target of the mobj
    pub target: Option<MobjId>,
    /// current spawned fire of the mobj
    pub tracer: Option<MobjId>,
    /// if exists, we are supporting/helping this object
    pub supported: Option<MobjId>,
    side: ClassSet,

    // objects that is above and below this one.  If there were several,
    // then the closest one (in Z) is chosen.  We are riding the below
    // object if the head height == our foot height.  We are being
    // ridden if our head == the above object's foot height.
    //
    pub above: Option<MobjId>,
    pub below: Option<MobjId>,

    /// -AJA- 1999/09/25: Path support.
    pub path_trigger: Option<RadScriptId>,
    /// if we're on a ladder, this is the linedef #, otherwise -1.
    ///
    /// `None` instead of -1.
    pub on_ladder: Option<LineId>,
    /// monster reload support: count the number of shots
    pub shot_count: i32,
    /// hash values for TUNNEL missiles
    ///
    /// The last two objects which were hit.  In C++, these are parts of their
    /// addresses.
    pub tunnel_hits: [Option<MobjId>; 2],
    /// touch list: sectors this thing is in or touches
    pub touched_sectors: Vec<SectorId>,
}

impl Mobj {
    /// The part of `P_MobjCreateObject` which depends only on the type of the
    /// thing.  [`MobjStore::create`](crate::domain::MobjStore::create) calls it.
    ///
    /// The caller sets the speed for fast monsters, the reaction time,
    /// `last_look`, the height and the space around the object.
    pub(crate) fn new(
        id: MobjId,
        thing_type: ThingTypeId,
        definition: &ThingType,
        position: Position,
        subsector: SubsectorId,
        properties: SectorId,
    ) -> Mobj {
        // if we have a spawnstate use that; else try the meanderstate
        // -ACB- 1998/09/06
        //
        // -AJA- So that the first action gets executed, the `next_state'
        //       is set to the first state and `tics' set to 0.
        //
        let states = [definition.spawn_state, definition.meander_state, definition.idle_state];
        let state = states.into_iter().flatten().next();

        // enable usable items
        let mut flags = definition.flags;
        if definition.extended_flags.contains(ExtendedFlags::USABLE) {
            flags.set(ThingFlags::TOUCHY, true);
        }

        Mobj {
            id,
            removed: false,
            thing_type,
            position,
            subsector,
            angle: Angle::ZERO,
            vertical_angle: Angle::ZERO,
            radius: definition.radius,
            height: definition.height,
            floor: 0.0,
            ceiling: 0.0,
            health: definition.spawn_health,
            state,
            tics: 0,
            flags,
            // -ACB- 1998/06/25 new mobj Stuff (1998/07/11 - invisibility added)
            extended_flags: definition.extended_flags,
            hyper_flags: definition.hyper_flags,
            visibility: definition.translucency,
            player: None,
            momentum: [0.0; 3],
            properties,
            dropoff: 0.0,
            speed: definition.speed,
            fuse: definition.fuse,
            tic_skip: 0,
            next_state: state,
            tag: 0,
            move_direction: MoveDirection::East,
            move_count: 0,
            reaction_time: 0,
            threshold: 0,
            last_look: 0,
            spawn_point: SpawnPoint::default(),
            original_height: 0.0,
            target_visibility: definition.translucency,
            current_attack: None,
            spread_count: 0,
            source: None,
            target: None,
            tracer: None,
            supported: None,
            side: definition.side,
            above: None,
            below: None,
            path_trigger: None,
            on_ladder: None,
            shot_count: 0,
            tunnel_hits: [None; 2],
            touched_sectors: Vec::new(),
        }
    }

    pub fn id(&self) -> MobjId {
        self.id
    }

    /// All references to other objects which are forgotten when these are removed.
    pub(crate) fn references(&self) -> [Option<MobjId>; 6] {
        [self.target, self.source, self.tracer, self.supported, self.above, self.below]
    }

    /// In the order of [`Mobj::references`].
    pub(crate) fn set_references(&mut self, references: [Option<MobjId>; 6]) {
        [self.target, self.source, self.tracer, self.supported, self.above, self.below] =
            references;
    }

    pub fn is_removed(&self) -> bool {
        self.removed
    }

    pub fn thing_type(&self) -> ThingTypeId {
        self.thing_type
    }

    pub fn position(&self) -> Position {
        self.position
    }

    /// useful macro for the vertical center of an object (`MO_MIDZ`)
    pub fn middle_z(&self) -> f32 {
        self.position.z + self.height / 2.0
    }

    pub fn subsector(&self) -> SubsectorId {
        self.subsector
    }

    pub fn angle(&self) -> Angle {
        self.angle
    }

    pub fn vertical_angle(&self) -> Angle {
        self.vertical_angle
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn height(&self) -> f32 {
        self.height
    }

    pub fn floor(&self) -> f32 {
        self.floor
    }

    pub fn ceiling(&self) -> f32 {
        self.ceiling
    }

    pub fn health(&self) -> f32 {
        self.health
    }

    pub fn state(&self) -> Option<StateId> {
        self.state
    }

    pub fn tics(&self) -> i32 {
        self.tics
    }

    pub fn flags(&self) -> ThingFlags {
        self.flags
    }

    pub fn extended_flags(&self) -> ExtendedFlags {
        self.extended_flags
    }

    pub fn hyper_flags(&self) -> HyperFlags {
        self.hyper_flags
    }

    pub fn visibility(&self) -> f32 {
        self.visibility
    }

    pub fn player(&self) -> Option<PlayerId> {
        self.player
    }

    /// What the renderer needs to know of this object.
    pub fn appearance(&self) -> MobjAppearance {
        MobjAppearance {
            thing_type: self.thing_type,
            position: self.position,
            subsector: self.subsector,
            angle: self.angle,
            vertical_angle: self.vertical_angle,
            radius: self.radius,
            height: self.height,
            floor: self.floor,
            ceiling: self.ceiling,
            state: self.state,
            tics: self.tics,
            flags: self.render_flags(),
            visibility: self.visibility,
            player: self.player,
            side: self.side,
        }
    }

    /// The object starts to think in this tic (the start of `P_MobjThinker`).  Its
    /// visibility approaches the target.
    pub fn start_tic(&mut self, events: &mut Vec<GameEvent>) {
        self.set_visibility((15.0 * self.visibility + self.target_visibility) / 16.0, events);
        self.send(MobjEvent::Ticked, events);
    }

    /// Moves the object (`P_ChangeThingPosition`).  The caller finds the subsector
    /// and the properties, and updates the lists of objects in the map.
    pub fn place(
        &mut self,
        position: Position,
        subsector: SubsectorId,
        properties: SectorId,
        events: &mut Vec<GameEvent>,
    ) {
        self.position = position;
        self.subsector = subsector;
        self.properties = properties;
        self.send(MobjEvent::Moved { position, subsector }, events);
    }

    /// Changes only the height.  C++ does this directly (`mo->z = …`), so the
    /// object keeps its place in the lists of the map.
    pub fn set_z(&mut self, z: f32, events: &mut Vec<GameEvent>) {
        if self.position.z != z {
            self.position.z = z;
            self.send(MobjEvent::ZChanged(z), events);
        }
    }

    /// Shows the movement which has just happened gradually, from the old position
    /// (`P_Move`).  `state` is the current one.
    pub fn smooth_movement(&self, from: Position, state: &State, events: &mut Vec<GameEvent>) {
        // -AJA- 2008/01/16: position interpolation
        let tics = state.tics.clamp(2, 10);
        self.send(MobjEvent::MovedSmoothly { from, tics }, events);
    }

    pub fn set_angle(&mut self, angle: Angle, events: &mut Vec<GameEvent>) {
        self.turn(angle, self.vertical_angle, events);
    }

    pub fn set_vertical_angle(&mut self, vertical_angle: Angle, events: &mut Vec<GameEvent>) {
        self.turn(self.angle, vertical_angle, events);
    }

    fn turn(&mut self, angle: Angle, vertical_angle: Angle, events: &mut Vec<GameEvent>) {
        if (self.angle, self.vertical_angle) != (angle, vertical_angle) {
            self.angle = angle;
            self.vertical_angle = vertical_angle;
            self.send(MobjEvent::Turned { angle, vertical_angle }, events);
        }
    }

    pub fn set_size(&mut self, radius: f32, height: f32, events: &mut Vec<GameEvent>) {
        if (self.radius, self.height) != (radius, height) {
            self.radius = radius;
            self.height = height;
            self.send(MobjEvent::SizeChanged { radius, height }, events);
        }
    }

    /// Sets the space between the floor and the ceiling.
    pub fn set_space(&mut self, floor: f32, ceiling: f32, events: &mut Vec<GameEvent>) {
        if (self.floor, self.ceiling) != (floor, ceiling) {
            self.floor = floor;
            self.ceiling = ceiling;
            self.send(MobjEvent::SpaceChanged { floor, ceiling }, events);
        }
    }

    /// Changes the state (`P_SetMobjState`).  The caller then performs its action.
    /// If there is no state, the object is removed instead, see
    /// [`MobjStore::remove`](crate::domain::MobjStore::remove).
    pub fn enter_state(&mut self, id: StateId, state: &State, events: &mut Vec<GameEvent>) {
        // ignore removed objects
        if self.removed {
            return;
        }
        self.state = Some(id);
        self.tics = state.tics;
        self.next_state = state.next;
        self.send(MobjEvent::StateEntered { state: id, tics: state.tics }, events);
    }

    /// Sets the number of tics left in this state.
    pub fn set_tics(&mut self, tics: i32, events: &mut Vec<GameEvent>) {
        if self.tics != tics {
            self.tics = tics;
            self.send(MobjEvent::TicsChanged(tics), events);
        }
    }

    pub fn set_health(&mut self, health: f32, events: &mut Vec<GameEvent>) {
        self.change_flags(events, |mobj| mobj.health = health);
    }

    pub fn set_flags(&mut self, flags: ThingFlags, events: &mut Vec<GameEvent>) {
        self.change_flags(events, |mobj| mobj.flags = flags);
    }

    pub fn set_extended_flags(&mut self, flags: ExtendedFlags, events: &mut Vec<GameEvent>) {
        self.change_flags(events, |mobj| mobj.extended_flags = flags);
    }

    pub fn set_hyper_flags(&mut self, flags: HyperFlags, events: &mut Vec<GameEvent>) {
        self.change_flags(events, |mobj| mobj.hyper_flags = flags);
    }

    /// Most flags cannot be seen, so there is only an event for the others.
    fn change_flags(&mut self, events: &mut Vec<GameEvent>, change: impl FnOnce(&mut Mobj)) {
        let before = self.render_flags();
        change(self);
        let after = self.render_flags();
        if before != after {
            self.send(MobjEvent::FlagsChanged(after), events);
        }
    }

    fn render_flags(&self) -> RenderFlags {
        let (flags, hyper_flags) = (self.flags, self.hyper_flags);
        let mut result = RenderFlags::NONE;
        result.set(RenderFlags::FUZZY, flags.contains(ThingFlags::FUZZY));
        result.set(RenderFlags::MISSILE, flags.contains(ThingFlags::MISSILE));
        result.set(RenderFlags::SPECIAL, flags.contains(ThingFlags::SPECIAL));
        let is_monster = self.extended_flags.contains(ExtendedFlags::MONSTER);
        result.set(RenderFlags::MONSTER, is_monster);
        result.set(RenderFlags::DEAD, self.health <= 0.0);
        result.set(RenderFlags::HOVER, hyper_flags.contains(HyperFlags::HOVER));
        result.set(RenderFlags::TILT, hyper_flags.contains(HyperFlags::TILT));
        let crouching = self.extended_flags.contains(ExtendedFlags::CROUCHING);
        result.set(RenderFlags::CROUCHING, crouching);
        result.set(RenderFlags::NO_Z_BUFFER, hyper_flags.contains(HyperFlags::NO_Z_BUFFER));
        result
    }

    /// Changes the visibility at once.  For a gradual change, set
    /// `target_visibility`.
    pub fn set_visibility(&mut self, visibility: f32, events: &mut Vec<GameEvent>) {
        if self.visibility != visibility {
            self.visibility = visibility;
            self.send(MobjEvent::VisibilityChanged(visibility), events);
        }
    }

    pub fn side(&self) -> ClassSet {
        self.side
    }

    pub fn set_side(&mut self, side: ClassSet, events: &mut Vec<GameEvent>) {
        if self.side != side {
            self.side = side;
            self.send(MobjEvent::SideChanged(side), events);
        }
    }

    pub fn set_player(&mut self, player: Option<PlayerId>, events: &mut Vec<GameEvent>) {
        if self.player != player {
            self.player = player;
            self.send(MobjEvent::PlayerChanged(player), events);
        }
    }

    /// Turns the object into another type of thing (`P_ActBecome`).  `fast` is the
    /// option for fast monsters.  The caller links it into the map again and
    /// changes its state.
    pub fn change_type(
        &mut self,
        thing_type: ThingTypeId,
        definition: &ThingType,
        fast: bool,
        events: &mut Vec<GameEvent>,
    ) {
        self.thing_type = thing_type;
        self.send(MobjEvent::TypeChanged(thing_type), events);

        self.set_size(definition.radius, definition.height, events);
        self.speed = definition.speed * if fast { definition.fast } else { 1.0 };

        // Note: health is not changed

        self.change_flags(events, |mobj| {
            mobj.flags = definition.flags;
            mobj.extended_flags = definition.extended_flags;
            mobj.hyper_flags = definition.hyper_flags;
        });

        self.target_visibility = definition.translucency;
        self.current_attack = None;
        self.set_skin(definition.model_skin, events);

        // handle dynamic lights
        let light = &definition.lights[0];
        if light.kind != DynamicLightKind::None {
            self.fade_light(light.radius, events);
            self.colour_light(light.colour, events);
        }
    }

    // The simulation does not use the skin, the light and the effects on the view of a
    // player, so they are not fields of `Mobj`.  It only tells the renderer to change them.

    /// Changes the skin of the model (`P_ActSetSkin`).
    pub fn set_skin(&self, skin: i32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::SkinChanged(skin), events);
    }

    /// Changes the radius of the dynamic light at once (`P_ActDLightSet`).
    pub fn set_light(&self, radius: f32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::LightSet(radius), events);
    }

    /// Changes the radius of the dynamic light gradually (`P_ActDLightFade`).
    pub fn fade_light(&self, radius: f32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::LightFaded(radius), events);
    }

    /// Changes the colour of the dynamic light (`P_ActDLightColour`).
    pub fn colour_light(&self, colour: Option<Colour>, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::LightColoured(colour), events);
    }

    /// Kick offset for vertangle (in mobj_t) (`kick_offset`)
    ///
    /// It gets smaller by itself.  The caller also uses 0 for a dead player.
    pub fn kick_view(&self, kick: f32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::ViewKicked(kick), events);
    }

    /// Gun flashes light up the screen (`extralight`, `A_Light0` to `A_Light2`).
    pub fn set_extra_light(&self, light: i32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::ExtraLightChanged(light), events);
    }

    /// Changes the colours of the view (`effect_colourmap`).
    pub fn set_effect_colourmap(&self, name: Option<&str>, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::EffectColourmapChanged(name.map(str::to_owned)), events);
    }

    /// The rest of the time of the effect of a powerup (`effect_left`).
    pub fn set_effect_tics(&self, tics: i32, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::EffectTicsChanged(tics), events);
    }

    /// Returns the sound category for an object (`P_MobjGetSfxCategory`).
    ///
    /// C++ also checks here whether it is the player whose view is displayed.  In
    /// Rust, `edge-sfx` does this.
    pub fn sound_role(&self) -> SoundRole {
        match self.player {
            Some(player) => SoundRole::Player(player),
            None if self.extended_flags.contains(ExtendedFlags::MONSTER) => SoundRole::Monster,
            None => SoundRole::Object,
        }
    }

    /// Starts a sound which moves with the object (`S_StartFX`).
    pub fn start_sound(
        &self,
        sound: SoundId,
        role: SoundRole,
        flags: SoundFlags,
        events: &mut Vec<GameEvent>,
    ) {
        events.push(GameEvent::Sound(SoundEvent::Started(SoundStart {
            sound,
            role,
            source: SoundSource::Mobj(self.id),
            position: Some(self.position),
            own_source: None,
            flags,
        })));
    }

    /// Starts the launch sound of this projectile (part of `DoLaunchProjectile`).
    ///
    /// For the player whose view is displayed, it comes from the player, so that a new
    /// shot can cut off the last one.  For all others, it moves with the projectile.
    /// The simulation does not know who is displayed, so `edge-sfx` decides.
    pub fn start_launch_sound(
        &self,
        shooter: &Mobj,
        sound: SoundId,
        flags: SoundFlags,
        events: &mut Vec<GameEvent>,
    ) {
        // `AttackSfxCat`
        let role = shooter.player.map_or(shooter.sound_role(), SoundRole::Weapon);
        let own_source = (SoundSource::Mobj(shooter.id), shooter.position);
        events.push(GameEvent::Sound(SoundEvent::Started(SoundStart {
            sound,
            role,
            source: SoundSource::Mobj(self.id),
            position: Some(self.position),
            own_source: shooter.player.map(|_| own_source),
            flags,
        })));
    }

    /// Stops all sounds of the object (`S_StopFX`).
    pub fn stop_sounds(&self, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Sound(SoundEvent::Stopped(SoundSource::Mobj(self.id))));
    }

    /// Marks the object as removed, and forgets all others.
    pub(crate) fn mark_removed(&mut self, events: &mut Vec<GameEvent>) {
        self.send(MobjEvent::Removed, events);
        self.removed = true;
        self.state = None;
        self.next_state = None;
        // Clear all references to other mobjs
        self.source = None;
        self.target = None;
        self.tracer = None;
        self.supported = None;
        self.above = None;
        self.below = None;
    }

    /// The renderer has already forgotten removed objects.
    fn send(&self, event: MobjEvent, events: &mut Vec<GameEvent>) {
        if !self.removed {
            events.push(GameEvent::Mobj { id: self.id, event });
        }
    }
}
