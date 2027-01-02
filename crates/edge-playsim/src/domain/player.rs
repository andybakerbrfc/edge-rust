use edge_core::domain::{
    Ammo, AmmoKind, ArmourKind, GameEvent, HeldWeapon, Keys, MobjId, PlayerActions,
    PlayerAppearance, PlayerEvent, PlayerId, Powerup, State, StateId, ThingTypeId, Weapon,
    WeaponLayer, WeaponSprite,
};

use crate::domain::{MobjStore, OverlaySprite};

/// How long a player has to attack for the rampage face, in tics.
const RAMPAGE_TICS: i32 = 70;

/// From this time on, the effect of a powerup becomes weaker.
const EFFECT_MAX_TIME: i32 = 5 * 35;

/// Extended player object info (`player_t`).
///
/// Two kinds of fields, as in [`Mobj`](crate::domain::Mobj):
///
/// - **Public fields** are used only by the simulation.
/// - **What can be seen** is in [`Player::appearance`].  It can only be changed with
///   methods which add a [`GameEvent`], so that others learn of each change at once and
///   in the right order.
///
/// The fields of `player_t` which are not here are listed in
/// `docs/data-structures.md`.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    id: PlayerId,
    appearance: PlayerAppearance,
    pub state: PlayerState,

    /// Base height above floor for viewz.  Tracks `std_viewheight' but
    /// is different when squatting (i.e. after a fall).
    pub view_height: f32,
    /// Bob/squat speed.
    pub delta_view_height: f32,
    /// standard viewheight, usually 75% of height.
    pub standard_view_height: f32,
    /// bounded/scaled total momentum.
    pub bob: f32,

    pub armour_types: [Option<ThingTypeId>; ArmourKind::COUNT],
    /// bitflag of powerups to be kept (esp. BERSERK)
    ///
    /// One `bool` for each in Rust.
    pub kept_powers: [bool; Powerup::COUNT],

    // weapons, either an index into the player->weapons[] array, or one
    // of the WPSEL_* values.
    pending_weapon: WeaponSelection,
    /// current weapon choice for each key (1..9 and 0)
    pub key_choices: [Option<usize>; 10],

    // True if button down last tic.
    attack_down: [bool; 2],
    use_down: bool,
    action_down: [bool; 2],
    // Bit flags, for cheats and debug.
    /// No clipping, walk through barriers. (`CF_NOCLIP`)
    pub no_clip: bool,
    /// No damage, no health loss. (`CF_GODMODE`)
    god_mode: bool,
    /// Refired shots are less accurate.
    pub refire: i32,

    pub total_frags: i32,
    // For intermission stats.
    pub kill_count: i32,
    pub item_count: i32,
    pub secret_count: i32,
    pub level_time: i32,

    pub flash: bool,
    /// In the order of [`WeaponLayer::ALL`].
    pub overlays: [OverlaySprite; WeaponLayer::ALL.len()],
    /// Current PSP for action
    pub action_layer: WeaponLayer,
    /// Implements a wait counter to prevent use jumping again
    /// -ACB- 1998/08/09
    jump_wait: i32,
    /// counter used to determine when to enter weapon idle states
    pub idle_wait: i32,
    pub splash_wait: i32,

    underwater: bool,
    swimming: bool,
    pub wet_feet: bool,
    /// how many tics to grin :-)
    grin_count: i32,
    /// how many tics player has been attacking (for rampage face)
    attack_down_count: i32,
    /// -AJA- 1999/08/10: This field is the state number which is
    /// remembered for WEAPON_NOFIRE_RETURN when the player lets go of
    /// the button.  Holds -1 if not fired or after changing weapons.
    //
    // (`None` instead of -1.)
    pub remembered_attack: [Option<StateId>; 2],
}

/// Player states. (`playerstate_e`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlayerState {
    /// Playing or camping.
    Live,
    /// Dead on the ground, view follows killer.
    Dead,
    /// Waiting to be respawned in the level.
    Reborn,
}

/// The weapon to change to (`weapon_selection_e`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponSelection {
    /// (for pending_wp only) no change is occuring
    NoChange,
    /// absolutely no weapon at all
    None,
    /// The position in [`Player::weapons`].
    Weapon(usize),
}

impl Player {
    /// A player before the first level (`P_CreatePlayer`).  The caller uses
    /// [`reborn`](Player::reborn) before the player enters a level.
    pub fn new(id: PlayerId, name: String, is_bot: bool) -> Player {
        Player {
            id,
            appearance: PlayerAppearance::new(name, is_bot),
            state: PlayerState::Dead,
            view_height: 0.0,
            delta_view_height: 0.0,
            standard_view_height: 0.0,
            bob: 0.0,
            armour_types: [None; ArmourKind::COUNT],
            kept_powers: [false; Powerup::COUNT],
            pending_weapon: WeaponSelection::NoChange,
            key_choices: [None; 10],
            attack_down: [false; 2],
            use_down: false,
            action_down: [false; 2],
            no_clip: false,
            god_mode: false,
            refire: 0,
            total_frags: 0,
            kill_count: 0,
            item_count: 0,
            secret_count: 0,
            level_time: 0,
            flash: false,
            overlays: Default::default(),
            action_layer: WeaponLayer::Weapon,
            jump_wait: 0,
            idle_wait: 0,
            splash_wait: 0,
            underwater: false,
            swimming: false,
            wet_feet: false,
            grin_count: 0,
            attack_down_count: 0,
            remembered_attack: [None; 2],
        }
    }

    /// Called after a player dies.
    /// Almost everything is cleared and initialised. (`player_s::Reborn`)
    pub fn reborn(&mut self, events: &mut Vec<GameEvent>) {
        self.clear_sprites(events);
        self.raise_weapon(None, events);
        self.set_mobj(None, events);
        self.set_zoom(0, events);
        self.set_health(0.0, events);
        for kind in ArmourKind::ALL {
            self.set_armour(kind, 0.0, events);
        }
        self.change(PlayerEvent::TotalArmourChanged(0.0), events);
        self.clear_powers(events);
        self.set_keys(Keys::NONE, events);
        for slot in 0..self.weapons().len() {
            self.set_weapon(slot, None, events);
        }
        self.change(PlayerEvent::AvailableWeaponsChanged([false; 10]), events);
        for kind in AmmoKind::ALL {
            self.set_ammo(kind, Ammo::default(), events);
        }
        self.set_air_in_lungs(0, events);
        self.set_damage_count(0, events);
        self.set_bonus_count(0, events);
        self.set_damage_pain(0.0, events);
        self.set_attacker(None, events);

        *self = Player {
            state: PlayerState::Live,
            // not cleared
            appearance: self.appearance.clone(),
            view_height: self.view_height,
            delta_view_height: self.delta_view_height,
            standard_view_height: self.standard_view_height,
            attack_down: self.attack_down,
            use_down: self.use_down,
            action_down: self.action_down,
            total_frags: self.total_frags,
            kill_count: self.kill_count,
            item_count: self.item_count,
            secret_count: self.secret_count,
            level_time: self.level_time,
            action_layer: self.action_layer,
            ..Player::new(self.id, String::new(), false)
        };
        self.update_actions(events);
    }

    /// Called when a player completes a level.
    /// For HUB changes, we keep powerups and keycards (`G_PlayerFinishLevel`)
    ///
    /// The caller cancels the invisibility of the map object.
    pub fn finish_level(
        &mut self,
        keep_keys: bool,
        mobjs: &MobjStore,
        events: &mut Vec<GameEvent>,
    ) {
        if !keep_keys {
            self.clear_powers(events);
            self.kept_powers = [false; Powerup::COUNT];
            self.set_keys(Keys::NONE, events);
        }
        if let Some(mobj) = self.mobj().and_then(|id| mobjs.get(id)) {
            mobj.set_extra_light(0, events); // cancel gun flashes

            // cancel colourmap effects
            mobj.set_effect_colourmap(None, events);
        }

        // no palette changes
        self.set_damage_count(0, events);
        self.set_damage_pain(0.0, events);
        self.set_bonus_count(0, events);
        self.set_grin_count(0, events);
    }

    /// Shows the effects of powerups on the view.  The caller does this in each tic,
    /// after the powerups have become weaker (the end of `P_UpdatePowerups`).
    ///
    /// The simulation does not keep the result, so there are events in each tic.
    pub fn show_effects(&self, mobjs: &MobjStore, events: &mut Vec<GameEvent>) {
        let Some(mobj) = self.mobj().and_then(|id| mobjs.get(id)) else { return };

        // Handling colourmaps.
        //
        // -AJA- 1999/07/10: Updated for colmap.ddf.
        //
        // !!! FIXME: overlap here with stuff in rgl_fx.cpp.
        let effects = [
            // -ACB- FIXME!!! Catch lookup failure!
            (Powerup::Invulnerable, Some("ALLWHITE")),
            (Powerup::Infrared, None),
            // -ACB- 1998/07/15 NightVision Code
            //
            // -ACB- FIXME!!! Catch lookup failure!
            (Powerup::NightVision, Some("ALLGREEN")),
        ];
        let active = effects.into_iter().find(|&(powerup, _)| self.power(powerup) > 0.0);
        let (colourmap, tics) = match active {
            Some((powerup, colourmap)) => {
                (colourmap, (self.power(powerup) as i32).min(EFFECT_MAX_TIME))
            }
            None => (None, 0),
        };
        mobj.set_effect_colourmap(colourmap, events);
        mobj.set_effect_tics(tics, events);
    }

    pub fn id(&self) -> PlayerId {
        self.id
    }

    /// Everything that the renderer, the automap and the status bar know too.
    pub fn appearance(&self) -> &PlayerAppearance {
        &self.appearance
    }

    /// The player enters the game, or a savegame was loaded.  Others then learn about
    /// everything at once.  Earlier events of this player can be thrown away.
    pub fn join(&self, events: &mut Vec<GameEvent>) {
        self.send(PlayerEvent::Joined(Box::new(self.appearance.clone())), events);
    }

    /// The player leaves the game.
    pub fn leave(&self, events: &mut Vec<GameEvent>) {
        self.send(PlayerEvent::Removed, events);
    }

    pub fn set_name(&mut self, name: String, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::NameChanged(name), events);
    }

    pub fn mobj(&self) -> Option<MobjId> {
        self.appearance.mobj
    }

    pub fn set_mobj(&mut self, mobj: Option<MobjId>, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::MobjChanged(mobj), events);
    }

    pub fn actual_speed(&self) -> f32 {
        self.appearance.actual_speed
    }

    pub fn set_actual_speed(&mut self, speed: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::SpeedChanged(speed), events);
    }

    /// `viewz`
    pub fn eye_height(&self) -> Option<f32> {
        self.appearance.eye_height
    }

    pub fn set_eye_height(&mut self, height: Option<f32>, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::EyeHeightChanged(height), events);
    }

    pub fn zoom_fov(&self) -> i32 {
        self.appearance.zoom_fov
    }

    pub fn set_zoom(&mut self, zoom: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::ZoomChanged(zoom), events);
    }

    pub fn health(&self) -> f32 {
        self.appearance.health
    }

    pub fn set_health(&mut self, health: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::HealthChanged(health), events);
    }

    pub fn armour(&self, kind: ArmourKind) -> f32 {
        self.appearance.armours[kind as usize]
    }

    /// The caller then calls
    /// [`update_total_armour`](Player::update_total_armour).
    pub fn set_armour(&mut self, kind: ArmourKind, amount: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::ArmourChanged { kind, amount }, events);
    }

    pub fn power(&self, powerup: Powerup) -> f32 {
        self.appearance.power(powerup)
    }

    pub fn set_power(&mut self, powerup: Powerup, amount: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::PowerChanged { powerup, amount }, events);
    }

    fn clear_powers(&mut self, events: &mut Vec<GameEvent>) {
        for powerup in Powerup::ALL {
            self.set_power(powerup, 0.0, events);
        }
    }

    pub fn keys(&self) -> Keys {
        self.appearance.keys
    }

    pub fn set_keys(&mut self, keys: Keys, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::KeysChanged(keys), events);
    }

    pub fn ammo(&self, kind: AmmoKind) -> Ammo {
        self.appearance.ammo[kind as usize]
    }

    pub fn set_ammo(&mut self, kind: AmmoKind, ammo: Ammo, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::AmmoChanged { kind, ammo }, events);
    }

    pub fn weapons(&self) -> &[Option<HeldWeapon>] {
        &self.appearance.weapons
    }

    /// Changes the weapon in this slot, or takes it away.
    pub fn set_weapon(
        &mut self,
        slot: usize,
        weapon: Option<HeldWeapon>,
        events: &mut Vec<GameEvent>,
    ) {
        self.change(PlayerEvent::WeaponChanged { slot, weapon }, events);
    }

    pub fn frags(&self) -> i32 {
        self.appearance.frags
    }

    pub fn set_frags(&mut self, frags: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::FragsChanged(frags), events);
    }

    pub fn air_in_lungs(&self) -> i32 {
        self.appearance.air_in_lungs
    }

    pub fn set_air_in_lungs(&mut self, air: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::AirChanged(air), events);
    }

    pub fn damage_count(&self) -> i32 {
        self.appearance.damage_count
    }

    pub fn set_damage_count(&mut self, count: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::DamageCountChanged(count), events);
    }

    pub fn bonus_count(&self) -> i32 {
        self.appearance.bonus_count
    }

    pub fn set_bonus_count(&mut self, count: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::BonusCountChanged(count), events);
    }

    pub fn damage_pain(&self) -> f32 {
        self.appearance.damage_pain
    }

    pub fn set_damage_pain(&mut self, pain: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::DamagePainChanged(pain), events);
    }

    pub fn attacker(&self) -> Option<MobjId> {
        self.appearance.attacker
    }

    pub fn set_attacker(&mut self, attacker: Option<MobjId>, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::AttackerChanged(attacker), events);
    }

    /// Forgets an attacker who was removed (part of `P_PlayerThink`).  The caller does
    /// this when the player starts to think, and before saving.
    pub fn clear_stale_attacker(&mut self, mobjs: &MobjStore, events: &mut Vec<GameEvent>) {
        let attacker = self.attacker().and_then(|id| mobjs.get(id));
        if attacker.is_none_or(|attacker| attacker.is_removed()) {
            self.set_attacker(None, events);
        }
    }

    // ---- What the player is doing ----
    //
    // Others only learn of the resulting [`PlayerActions`].

    pub fn pending_weapon(&self) -> WeaponSelection {
        self.pending_weapon
    }

    pub fn set_pending_weapon(
        &mut self,
        pending_weapon: WeaponSelection,
        events: &mut Vec<GameEvent>,
    ) {
        self.pending_weapon = pending_weapon;
        self.update_actions(events);
    }

    pub fn attack_down(&self) -> [bool; 2] {
        self.attack_down
    }

    pub fn set_attack_down(&mut self, attack_down: [bool; 2], events: &mut Vec<GameEvent>) {
        self.attack_down = attack_down;
        self.update_actions(events);
    }

    pub fn use_down(&self) -> bool {
        self.use_down
    }

    pub fn set_use_down(&mut self, use_down: bool, events: &mut Vec<GameEvent>) {
        self.use_down = use_down;
        self.update_actions(events);
    }

    pub fn action_down(&self) -> [bool; 2] {
        self.action_down
    }

    pub fn set_action_down(&mut self, action_down: [bool; 2], events: &mut Vec<GameEvent>) {
        self.action_down = action_down;
        self.update_actions(events);
    }

    pub fn god_mode(&self) -> bool {
        self.god_mode
    }

    pub fn set_god_mode(&mut self, god_mode: bool, events: &mut Vec<GameEvent>) {
        self.god_mode = god_mode;
        self.update_actions(events);
    }

    pub fn jump_wait(&self) -> i32 {
        self.jump_wait
    }

    pub fn set_jump_wait(&mut self, jump_wait: i32, events: &mut Vec<GameEvent>) {
        self.jump_wait = jump_wait;
        self.update_actions(events);
    }

    pub fn underwater(&self) -> bool {
        self.underwater
    }

    pub fn set_underwater(&mut self, underwater: bool, events: &mut Vec<GameEvent>) {
        self.underwater = underwater;
        self.update_actions(events);
    }

    pub fn swimming(&self) -> bool {
        self.swimming
    }

    pub fn set_swimming(&mut self, swimming: bool, events: &mut Vec<GameEvent>) {
        self.swimming = swimming;
        self.update_actions(events);
    }

    pub fn grin_count(&self) -> i32 {
        self.grin_count
    }

    pub fn set_grin_count(&mut self, grin_count: i32, events: &mut Vec<GameEvent>) {
        self.grin_count = grin_count;
        self.update_actions(events);
    }

    pub fn attack_down_count(&self) -> i32 {
        self.attack_down_count
    }

    pub fn set_attack_down_count(&mut self, attack_down_count: i32, events: &mut Vec<GameEvent>) {
        self.attack_down_count = attack_down_count;
        self.update_actions(events);
    }

    fn update_actions(&mut self, events: &mut Vec<GameEvent>) {
        let changing = matches!(self.pending_weapon, WeaponSelection::Weapon(_));
        let mut actions = PlayerActions::NONE;
        for (action, on) in [
            (PlayerActions::UNDER_WATER, self.underwater),
            (PlayerActions::SWIMMING, self.swimming),
            (PlayerActions::JUMPING, self.jump_wait > 0),
            (PlayerActions::ATTACKING, self.attack_down[0] || self.attack_down[1]),
            (PlayerActions::RAMPAGING, self.attack_down_count >= RAMPAGE_TICS),
            (PlayerActions::GRINNING, self.grin_count > 0),
            (PlayerActions::USING, self.use_down),
            (PlayerActions::ACTION_1, self.action_down[0]),
            (PlayerActions::ACTION_2, self.action_down[1]),
            (PlayerActions::CHANGING_WEAPON, changing),
            (PlayerActions::GOD_MODE, self.god_mode),
        ] {
            actions.set(action, on);
        }
        self.change(PlayerEvent::ActionsChanged(actions), events);
    }

    // ---- The weapon in the hands ----

    /// The position in [`Player::weapons`] (`ready_wp`).
    pub fn ready_weapon(&self) -> Option<usize> {
        self.appearance.ready_weapon
    }

    /// Takes a weapon in the hands (part of `P_BringUpWeapon`).
    ///
    /// The model of the weapon then does not change gradually from the last one, also
    /// if it is the same weapon.
    pub fn raise_weapon(&mut self, weapon: Option<usize>, events: &mut Vec<GameEvent>) {
        self.change_always(PlayerEvent::WeaponRaised(weapon), events);
    }

    /// The model of the weapon in this slot gets another skin.  The simulation does
    /// not keep it.  This must be called for each new weapon.
    pub fn set_weapon_skin(&self, slot: usize, skin: i32, events: &mut Vec<GameEvent>) {
        self.send(PlayerEvent::WeaponSkinChanged { slot, skin }, events);
    }

    pub fn sprite(&self, layer: WeaponLayer) -> &WeaponSprite {
        self.appearance.sprite(layer)
    }

    pub fn set_sprite_tics(&mut self, layer: WeaponLayer, tics: i32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::WeaponTicsChanged { layer, tics }, events);
    }

    pub fn move_sprite(&mut self, layer: WeaponLayer, x: f32, y: f32, events: &mut Vec<GameEvent>) {
        self.change(PlayerEvent::WeaponMoved { layer, x, y }, events);
    }

    /// handle translucency fades (part of `P_MovePsprites`)
    pub fn fade_sprite(&mut self, layer: WeaponLayer, events: &mut Vec<GameEvent>) {
        let target = self.overlays[layer as usize].target_visibility;
        let visibility = (34.0 * self.sprite(layer).visibility + target) / 35.0;
        self.change(PlayerEvent::WeaponVisibilityChanged { layer, visibility }, events);
    }

    /// Enters a state, or removes the sprite (`P_SetPsprite`).
    ///
    /// The caller first looks for the label of an inherited state in the weapon, and
    /// executes the action of the state afterwards.
    pub fn enter_weapon_state(
        &mut self,
        layer: WeaponLayer,
        state: Option<(StateId, &State)>,
        events: &mut Vec<GameEvent>,
    ) {
        let WeaponSprite { state: old, tics, .. } = *self.sprite(layer);
        self.overlays[layer as usize].next_state = state.and_then(|(_, state)| state.next);
        if state.is_some() {
            self.action_layer = layer;
        }
        if old.is_some() || state.is_some() {
            let tics = state.map_or(tics, |(_, state)| state.tics);
            let state = state.map(|(id, _)| id);
            self.change_always(PlayerEvent::WeaponStateEntered { layer, state, tics }, events);
        }
    }

    /// remove all psprites (part of `P_SetupPsprites`)
    pub fn clear_sprites(&mut self, events: &mut Vec<GameEvent>) {
        for layer in WeaponLayer::ALL {
            self.enter_weapon_state(layer, None, events);
            self.set_sprite_tics(layer, 0, events);
            self.move_sprite(layer, 0.0, 0.0, events);
            let visibility = 1.0;
            self.change(PlayerEvent::WeaponVisibilityChanged { layer, visibility }, events);
            self.overlays[layer as usize] = OverlaySprite::default();
        }
    }

    /// Must be called as soon as the player has received or lost
    /// a weapon.  Updates the status bar icons. (`P_UpdateAvailWeapons`)
    ///
    /// C++ calls it too early if a weapon is upgraded, see number 25 in
    /// `docs/observed-bugs.md`.
    pub fn update_available_weapons(&mut self, weapons: &[Weapon], events: &mut Vec<GameEvent>) {
        let mut keys = [false; 10];
        for held in self.weapons().iter().flatten().filter(|held| held.owned) {
            let key = usize::try_from(weapons[held.weapon.0].bind_key).ok();
            // update the status bar icons
            if let Some(available) = key.and_then(|key| keys.get_mut(key)) {
                *available = true;
            }
        }
        self.change(PlayerEvent::AvailableWeaponsChanged(keys), events);
    }

    /// `P_UpdateTotalArmour`
    pub fn update_total_armour(&mut self, events: &mut Vec<GameEvent>) {
        let mut total = 0.0;
        for (amount, armour_type) in self.appearance.armours.iter().zip(&mut self.armour_types) {
            total += amount;
            // forget the association once fully depleted
            if *amount <= 0.0 {
                *armour_type = None;
            }
        }
        if total > 999.0 {
            total = 999.0;
        }
        self.change(PlayerEvent::TotalArmourChanged(total), events);
    }

    fn change(&mut self, event: PlayerEvent, events: &mut Vec<GameEvent>) {
        if self.appearance.apply(&event) {
            self.send(event, events);
        }
    }

    /// For events which matter even if the values stay the same.
    fn change_always(&mut self, event: PlayerEvent, events: &mut Vec<GameEvent>) {
        self.appearance.apply(&event);
        self.send(event, events);
    }

    fn send(&self, event: PlayerEvent, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Player { id: self.id, event });
    }
}
