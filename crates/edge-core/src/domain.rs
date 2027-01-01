//! The definitions of the game, and the events which the simulation sends to the
//! renderer, the automap, the sound code and the status bar.

mod action;
mod angle;
mod animation;
mod attack;
mod benefit;
mod class_set;
mod colour;
mod colourmap;
mod condition;
mod damage;
mod definitions;
mod extra_floor_store;
mod flag_set;
mod font;
mod game;
mod game_event;
mod ids;
mod image;
mod language_store;
mod level;
mod line_event;
mod line_type;
mod mobj_event;
mod moving_plane;
mod player_appearance;
mod player_event;
mod playlist_entry;
mod position;
mod rad_script;
mod rad_script_action;
mod sector_event;
mod sector_light;
mod sector_type;
mod shared_list;
mod sound;
mod sound_event;
mod state;
mod style;
mod surface;
mod switch;
mod thing_type;
mod weapon;
mod when_appear;

pub use action::{Action, Become, ThingAction, WeaponAction};
pub use angle::Angle;
pub use animation::{Animation, AnimationKind};
pub use attack::{Attack, AttackFlags, AttackStyle};
pub use benefit::{AmmoKind, ArmourKind, Benefit, BenefitKind, Keys, PickupEffect, Powerup};
pub use class_set::ClassSet;
pub use colour::Colour;
pub use colourmap::{Colourmap, ColourmapSpecial};
pub use condition::{Condition, ConditionKind};
pub use damage::{Damage, LabelOffset};
pub use definitions::Definitions;
pub use extra_floor_store::{ExtraFloorAppearance, ExtraFloorStore};
pub use font::{Font, FontKind, FontPatch};
pub use game::{Game, IntermissionAnimation, IntermissionFrame, LightingModel, MapPosition};
pub use game_event::GameEvent;
pub use ids::{
    AttackId, LineId, LineTypeId, MobjId, PlayerId, RadScriptId, SectorId, SectorTypeId, SoundId,
    SubsectorId, ThingTypeId, WeaponId,
};
pub use image::{
    BuiltinImage, FixTransparency, Image, ImageFormat, ImageKind, ImageNamespace, ImageSpecial,
};
pub use language_store::LanguageStore;
pub use level::{Finale, IntermissionStyle, Level, LevelSettings};
pub use line_event::{LineAppearance, LineEvent, MapLineFlags, SideAppearance, WallPart};
pub use line_type::{
    Activators, Donut, ExitKind, ExtraFloor, ExtraFloorKind, LineEffects, LineFlags, LineTrigger,
    LineType, PortalEffects, SectorEffects, SlideKind, SlidingDoor, SlopeKinds, Teleport,
    TeleportFlags, TriggerEffect, WallParts,
};
pub use mobj_event::{MobjAppearance, MobjEvent, RenderFlags};
pub use moving_plane::{HeightBase, HeightReference, MovementKind, MovingPlane, PlaneDefault};
pub use player_appearance::{Ammo, HeldWeapon, PlayerActions, PlayerAppearance, WeaponSprite};
pub use player_event::{PlayerEvent, WeaponLayer};
pub use playlist_entry::{MusicFormat, MusicSource, PlaylistEntry};
pub use position::Position;
pub use rad_script::{OnDeath, OnHeight, RadScript, RadScriptMap, RadScriptState};
pub use rad_script_action::{
    ChangeTexture, RadScriptAction, ScriptHeight, ScriptReference, SectorReference, SpawnThing,
    TexturePart, ThingReference, Tip, TipContent, TipProperties,
};
pub use sector_event::{Plane, SectorAppearance, SectorEvent, SlopePlane};
pub use sector_light::{LightKind, SectorLight};
pub use sector_type::{SectorFlags, SectorType};
pub use shared_list::SharedList;
pub use sound::Sound;
pub use sound_event::{SoundEvent, SoundFlags, SoundRole, SoundSource, SoundStart};
pub use state::{ModelFrame, State, StateGraphic, StateGroup, StateId};
pub use style::{BackgroundStyle, SoundStyle, Style, StyleSpecial, TextStyle};
pub use surface::{ImageReference, SurfaceAppearance, SurfaceEvent};
pub use switch::Switch;
pub use thing_type::{
    DynamicLight, DynamicLightKind, ExtendedFlags, GlowKind, HyperFlags, SpriteAlignment,
    ThingFlags, ThingType, Weakness,
};
pub use weapon::{Weapon, WeaponAttack, WeaponFlags};
pub use when_appear::WhenAppear;
