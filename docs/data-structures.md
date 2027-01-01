# Data structures of the game world

How the data of the game world is divided between the simulation, the renderer, the sound code and the status bar.

In C++, they all read and write the same structures, such as `mobj_t`. This saved memory on the computers of 1993. In Rust, pointers to shared data are not possible without `unsafe`, so each part gets its own structure:

| C++ | Simulation (`edge-playsim`) | Renderer (`edge-renderer`) | Automap (`edge-automap`) | Sound (`edge-sfx`) | Status bar (`edge-hud`) |
|---|---|---|---|---|---|
| `mobj_t` | `Mobj` | `Robj` | `AutomapObject` | `Sobj` | |
| `sector_t`, with `region_properties_t`, `extrafloor_t` and `surface_t` | `Sector` | `Rsector` | In `AutomapLevel` | | |
| `line_t` and `side_t`, with `slider_move_t` | `Line` | `Rline` | In `AutomapLevel` | | |
| `player_t`, with `pspdef_t` and `playerweapon_t` | `Player` | `Rplayer` | In `AutomapLevel` | | `HudPlayer` |

These crates do not depend on each other. They share only `edge-core` and the [shape of the level](#shape-of-the-level) in `edge-bsp`.

**The main principle:** what does not influence the simulation is not shared with it. The simulation does not store it, read it or save it, see [State of the renderer](#state-of-the-renderer). They share only the types in `edge-core`.

None of this is connected to the engine yet. The [migration plan](rust-migration.md) still keeps the C++ structures until their last C++ user is ported.

## How the data flows

```mermaid
flowchart LR
    sim["Simulation<br>Mobj, Sector, Line, Player"] -->|"list of GameEvent"| tic["Main loop"]
    tic --> render["Renderer<br>Robj, Rsector, Rline, Rplayer"]
    tic --> automap["Automap<br>AutomapLevel"]
    tic --> sound["Sound code<br>Sobj"]
    tic --> hud["Status bar<br>HudPlayer"]
```

A tic returns a list of events, in the order in which they happened. The others each follow this list. Nothing flows back.

What the simulation shares with another part is in a type of `edge-core`, such as `SectorAppearance`. Both sides have their own copy. For sectors, lines and players, both use the same method, `apply`, to change it.

Each change is one event, sent at once. So the list shows in which order things happened, also within a tic: a listener can see that a player was hurt first and then picked up a medikit. If a value does not change, there is no event.

## The fields of `mobj_t`

The uses of each field were counted by marking it as `deprecated` and compiling all files that use it. Numbers are *reads / writes* in the source code. Savegames (`sv_*.cc`) are left out, because they use nearly all fields.

- **Simulation:** `p_*`, `rad_*`, `e_*`, `g_*` and, for `mobj_t`, the scripts of the status bar (`vm_*`).
- **Display:** the renderer (`r_*`) and the automap and cheats (`am_*`, `m_cheat.cc`).
- **Sound:** `s_*`.

### Used only by the simulation

These are public fields of `Mobj`. Changing them creates no event.

| `mobj_t` | `Mobj` | Simulation |
|---|---|---:|
| `mom` | `momentum` | 56 / 112 |
| `dropoffz` | `dropoff` | 1 / 2 |
| `speed` | same | 26 / 5 |
| `fuse` | same | 4 / 3 |
| `tic_skip` | same | 1 / 2 |
| `next_state` | same | 11 / 5 |
| `tag` | same | 3 / 6 |
| `movedir` | `move_direction` | 19 / 16 |
| `movecount` | `move_count` | 8 / 6 |
| `reactiontime` | `reaction_time` | 4 / 7 |
| `threshold` | same | 4 / 7 |
| `lastlook` | `last_look` | 4 / 2 |
| `spawnpoint` | `spawn_point` | 15 / 19 |
| `origheight` | `original_height` | 1 / 1 |
| `vis_target` | `target_visibility` | 5 / 23 |
| `currentattack` | `current_attack` | 68 / 10 |
| `spreadcount` | `spread_count` | 1 / 3 |
| `source`, `target`, `tracer` | same | 120 / 0 (1) |
| `supportobj`, `above_mo`, `below_mo` | `supported`, `above`, `below` | 51 / 0 (1) |
| `side` | same | (2) |
| `path_trigger` | same | 6 / 3 |
| `on_ladder` | same, `None` instead of -1 | 8 / 3 |
| `shot_count` | same | 1 / 3 |
| `tunnel_hash` | `tunnel_hits` | 3 / 2 |
| `touch_sectors` | `touched_sectors` | 6 / 4 |
| `props` | `properties` | 3 / 1 (3) |

1. They are written only by methods such as `SetTarget`.
2. The count is not reliable, because `side` is used with `&`.
3. The renderer reads it once, for models. It can calculate it from the position.

### Used by the simulation and the display

Both `Mobj` and `Robj` have these. In `Mobj`, they are private, and only methods which create an event can change them. In `Robj`, they are together in `MobjAppearance`.

| `mobj_t` | `Mobj` | Simulation | Display | Sound | Event |
|---|---|---:|---:|---:|---|
| `x`, `y`, `z` | `position` | 496 / 24 | 90 / 0 | 14 / 0 | `Moved`, `ZChanged` |
| `subsector` | same | 27 / 1 | 7 / 0 | | `Moved` |
| `angle`, `vertangle` | `angle`, `vertical_angle` | 84 / 65 | 12 / 0 | 1 / 0 | `Turned` |
| `radius`, `height` | same | 158 / 23 | 31 / 0 | | `SizeChanged` |
| `floorz`, `ceilingz` | `floor`, `ceiling` | 37 / 8 | 10 / 0 | | `SpaceChanged` |
| `state` | same | 83 / 3 | 20 / 0 | | `StateEntered` |
| `tics` | same | 12 / 17 | 1 / 0 | | `StateEntered`, `TicsChanged` |
| `flags`, `extendedflags`, `hyperflags` | `flags`, `extended_flags`, `hyper_flags` | 197 / 80 | 17 / 0 | | `FlagsChanged` |
| `health` | same | 31 / 11 | 2 / 1 | | `FlagsChanged` |
| `visibility` | same | 6 / 6 | 4 / 0 | | `VisibilityChanged` |
| `info` | `thing_type` | 355 / 11 | 39 / 0 | | `TypeChanged` |
| `player` | same | 164 / 4 | 18 / 0 | | `PlayerChanged` |

- **Flags.** Of about 70 flags, the display needs only 7, and whether the health is above 0. These are in `RenderFlags`. There is no event if only other flags change.
- **Writes of the display** are cheats, which belong to the simulation.
- **`mo->flags & MF_MISSILE` and `mo->info->flags & MF_MISSILE`** are different in the renderer. The first one is in `RenderFlags`, the second one in the definition.

### Used only by the display

`Mobj` does not have these. The simulation sends an event when something happens to them, and `Robj` does the rest.

| `mobj_t` | `Robj` | Event |
|---|---|---|
| `dlight.r`, `dlight.target` | `light.radius`, `light.target` | `LightSet`, `LightFaded`, `Ticked` |
| `dlight.color` | `light.colour` | `LightColoured` |
| `dlight.shader` | Not there yet. The renderer creates it when needed | |
| `model_skin` | same | `SkinChanged` |
| `model_last_frame` | `last_model_state` | `StateEntered`. `Robj` compares the old and the new state |
| `lerp_from`, `lerp_pos`, `lerp_num` | `interpolation` | `MovedSmoothly`, `Ticked` |
| `dlnext`, `dlprev` | Not there yet, see [Lists](#lists) | |

`Ticked` is sent for each object when it starts to think. This is when C++ fades the light and continues a smooth movement. An event for the whole tic would do this at another moment than C++ if an object changes the light of another one.

### No longer needed

| `mobj_t` | Why |
|---|---|
| `refcount` | A `MobjId` has a generation number. The id of a deleted object finds nothing |
| `validcount` | Nothing uses it. Lines have their own |
| `ride_dx`, `ride_dy` | Only savegames use them |
| `next`, `prev` | In `MobjStore`, see [Lists](#lists) |
| `bnext`, `bprev`, `snext`, `sprev` | See [Lists](#lists) |

## Sectors

`Sector` has public fields which only the simulation uses. Everything else is in its `SectorAppearance`, and only methods which create an event can change it. In `&sector->floor`, taking the address counts as a write.

### Used only by the simulation

| `sector_t` | `Sector` | Simulation |
|---|---|---:|
| `props.type`, `props.special` | `properties.number`, `properties.special` | 19 / 9 |
| `props.gravity`, `friction`, `viscosity`, `drag` | `properties`, same names | 15 / 22 |
| `props.push` | `properties.push` | 12 / 14 |
| `floor.scroll`, `ceil.scroll` | `floor_scroll`, `ceiling_scroll` | 8 / 18 (1) |
| `control_floors`, `extrafloor_t::ctrl_next` | `control_floors` | 8 / 2 |
| `soundtraversed`, `sound_player` | `sound_traversed`, `sound_player` | 2 / 3 |
| `sfx_origin` | `sound_origin` | 0 / 22 |
| `touch_things` | `touching` | 5 / 2 |
| `sight_gaps`, `sight_gap_num`, `max_gaps` | `sight_gaps` | 10 / 4 |

1. All surfaces together, also those of sides.

### Used by the simulation and the display

| `sector_t` | `SectorAppearance` | Simulation | Display | Event |
|---|---|---:|---:|---|
| `f_h`, `c_h` | `floor_height`, `ceiling_height` | 138 / 6 | 95 / 0 | `HeightChanged` |
| `props.lightlevel` | `light` | 12 / 17 | 2 / 0 | `LightChanged` |
| `props.colourmap` | `colourmap` | 1 / 6 | 7 / 0 | `ColourmapChanged` |
| `floor`, `ceil` | same, `ceiling` | 29 / 59 | 13 / 8 | `SurfaceChanged` |
| `f_slope`, `c_slope` | `floor_slope`, `ceiling_slope` | 6 / 2 | 12 / 0 | `SlopeChanged` |
| `bottom_ef`, `top_ef`, `bottom_liq`, `top_liq`, `higher`, `lower` | `extra_floors.solid`, `extra_floors.liquid` | 70 / 16 | 19 / 0 | `ExtraFloorsChanged` |
| `p` | `extra_floors.properties` | 3 / 3 | 2 / 0 | `ExtraFloorsChanged` |
| `tag` | same | 14 / 1 | 4 / 0 | None, it never changes |

**Surfaces** (`surface_t`) are the same for sectors and sides:

| `surface_t` | `SurfaceAppearance` | Simulation | Display | Event |
|---|---|---:|---:|---|
| `image` | same, a name instead of a pointer | 45 / 23 | 48 / 0 | `ImageChanged` |
| `offset` | same | 13 / 13 | 8 / 0 | `OffsetChanged`, in each tic while scrolling |
| `translucency` | same | 2 / 11 | 6 / 0 | `TranslucencyChanged` |
| `x_mat`, `y_mat` | `x_matrix`, `y_matrix` | 3 / 29 | 11 / 0 | `MatrixChanged` |
| `override_p` | `lit_by`, the number of a sector | 0 / 7 | 6 / 0 | `LightSourceChanged` |

**Extrafloors** (`extrafloor_t`) are sent as a complete list:

- **The simulation calculates** their order, their heights, and which sector gives the light below each one. The renderer does not repeat this.
- **The surfaces** are those of the control sector. `top_surface` and `bottom_surface` say which ones. They need no event of their own.
- **Liquids keep their order** when they move through each other, as in C++.
- **`move_plane` and `move_controlled_floors`** are two separate steps, because C++ moves the things between them. In this moment, an extrafloor still has its old height.

### Used only by the display

| `sector_t` | In Rust |
|---|---|
| `sky_h` | `sky_height` in `Rsector`. `Rmap` calculates it when a level starts or a plane becomes a sky, as in C++. C++ does not do this if the floor around a donut becomes a sky. This makes a difference only if a ceiling with a sky has moved before |
| `glow_things` | Not there yet. It is the list of dynamic lights of `Robj`, see [Lists](#lists) |
| `subsector_t::deep_ref` | `deep_water` in `Subsector`, see [Shape of the level](#shape-of-the-level) |

### No longer needed

| C++ | Why |
|---|---|
| `tag_next`, `tag_prev` | `SectorStore::with_tag` searches the sectors. The order is the same |
| `exfloor_first`, `exfloor_used`, `exfloor_max` | The lists can grow |
| `extrafloor_t::sector`, `top`, `bottom` | Known from the list and the kind of the extrafloor |
| `validcount` | A list of visited sectors during the search |

## Lines

A `Line` contains its sides, because nothing uses a side without its line.

### Used only by the simulation

| C++ | `Line` | Simulation |
|---|---|---:|
| `line_t::tag`, `count` | same | 32 / 6 |
| `line_t::gaps`, `gap_num`, `max_gaps` | `gaps` | 40 / 7 |
| `surface_t::scroll` | `scroll` | 8 / 18 |
| `slider_move_t`, without `opening` | `slider` (`SliderMove`) | 24 / 18 |

### Used by the simulation and the display

| C++ | `LineAppearance` | Simulation | Display | Event |
|---|---|---:|---:|---|
| `side_t::top`, `middle`, `bottom` | `sides`, with the same names | 44 / 51 | 14 / 10 | `SurfaceChanged`, such as for switches |
| `line_t::flags` | `flags` | 28 / 11 | 12 / 2 | `FlagsChanged` |
| `line_t::special` | `line_type` | 39 / 9 | 10 / 0 | `TypeChanged` |
| `line_t::blocked` | same | 1 / 3 | 1 / 0 | `BlockedChanged` |
| `line_t::slide_door` | `sliding_door` | 5 / 4 | 3 / 0 | `SlidingDoorChanged` |
| `slider_move_t::opening` | `opening` | 4 / 4 | 1 / 0 | `Opened` |
| `line_t::portal_pair` | `portal` | 2 / 3 | 3 / 0 | `PortalLinked` |
| `side_t::sector`, `midmask_offset` | `sides[…].sector`, `middle_offset` | 14 / 6 | 3 / 1 | None, they never change |

- **Flags.** The display needs 6 of them (`MapLineFlags::VISIBLE`). There is no event if only others change, such as whether the line stops monsters.
- **`MLF_Mapped`** is the only value which C++ writes in the renderer: the line was seen, so the automap shows it. It is now `mapped` in `Rline`. The flag has only the value from the level file, and the simulation does not read it.
- **`blocked`** is not calculated in `Rline`. It also depends on when C++ has calculated it last.

`validcount` is no longer needed, as for sectors.

## Players

`player_t` has about 90 fields. What others can see is in `PlayerAppearance` in `edge-core`. `Player`, `Rplayer` and `HudPlayer` each have a copy of it.

- **Each change is an event of its own,** such as `HealthChanged` or `AmmoChanged`. The fields are private, and the methods which change them create the event.
- **`Joined`** is the first event of a player and contains all values. It is sent when a player enters the game, and after loading a savegame (`Player::join`).
- **Two events are also sent if the values stay the same:** `WeaponStateEntered` and `WeaponRaised`. The model of a weapon changes gradually from the last state to the next one, and these start and end this change.
- **Skins of weapons** (`WeaponSkinChanged`) are not in `PlayerAppearance`, because the simulation does not store them.

### Used only by the simulation

| `player_t` | `Player` |
|---|---|
| `playerstate`, `refire`, `flash`, `action_psp` | `state`, same, same, `action_layer` |
| `viewheight`, `deltaviewheight`, `std_viewheight`, `bob` | `view_height`, `delta_view_height`, `standard_view_height`, same |
| `armour_types`, `keep_powers`, `key_choices` | same, `kept_powers`, same |
| `totalfrags`, `killcount`, `itemcount`, `secretcount`, `leveltime` | `total_frags`, `kill_count`, `item_count`, `secret_count`, `level_time` |
| `idlewait`, `splashwait`, `wet_feet`, `remember_atk` | `idle_wait`, `splash_wait`, same, `remembered_attack` |
| `cheats` (`CF_NOCLIP`) | `no_clip` |
| `pspdef_t::next_state`, `vis_target` | `next_state`, `target_visibility` in `OverlaySprite` |

### Used by the display or the status bar

The simulation writes all of them. *Reads* of the display (`r_*`, `am_*`) and of the status bar (`vm_player.cc`):

| `player_t` | `Player` | Display | Status bar |
|---|---|---:|---:|
| `mo` | `mobj` | 30 | 19 (1) |
| `viewz`, `zoom_fov` | `eye_height`, same | 3 | |
| `bonuscount` | `bonus_count` | 2 | |
| `damagecount` | `damage_count` | 1 | 2 |
| `kick_offset`, `extralight`, `effect_colourmap`, `effect_left` | Only in `Robj`, as `view` (3) | 16 | |
| `psprites` | `sprites` | 4 | |
| `weapon_last_frame` | Only in `Rplayer`, as `last_weapon_state` | 2 | |
| `health` | same | 1 | 1 |
| `powers` | same | 12 | 2 |
| `ready_wp`, `weapons` | `ready_weapon`, same | 11 | 12 |
| `playerweapon_t::model_skin` | Only in `Rplayer`, as `weapon_skins` | 1 | |
| `armours`, `totalarmour`, `cards`, `ammo` | same, `total_armour`, `keys`, same | | 6 |
| `avail_weapons` | `available_weapons` | | 1 |
| `frags`, `actual_speed`, `air_in_lungs`, `damage_pain`, `playername` | same, same, same, same, `name` | | 6 |
| `attacker` | same | | 13 (1) |
| `attackdown`, `usedown`, `actiondown`, `jumpwait`, `attackdown_count`, `grin_count`, `pending_wp`, `swimming`, `underwater`, `cheats` (`CF_GODMODE`) | `attack_down` and so on | | 13 (2) |
| `playerflags` (`PFL_Bot`) | `is_bot` | | 1 |

1. The status bar needs values of the player's map object and of the attacker, such as their type, position and side. It follows the events of all map objects, because each of them can become an attacker, and keeps these values in `HudObject`. `SideChanged` and `RenderFlags::CROUCHING` are only for the status bar. A removed attacker is still shown until the player thinks again (`Player::clear_stale_attacker`), as in C++.
2. Scripts can only ask for yes or no. These are `PlayerActions`, without the counters. There is an event only if one of the answers changes.
3. The simulation writes these values but never reads them, so it does not keep them. They are events of the map object of the player: `ViewKicked`, `ExtraLightChanged`, `EffectColourmapChanged` and `EffectTicsChanged`. A kick is sent once, and the renderer makes it weaker in each tic. `Player::show_effects` sends the effects of powerups in each tic.

The functions which scripts can call, such as `player.main_ammo`, are methods of `HudPlayer`. This shows that `PlayerAppearance` and `HudObject` contain enough. Connecting them to COAL is not done yet.

### No longer needed

| `player_t` | Why |
|---|---|
| `face_index`, `face_count` | C++ only sets them to 0 |
| The fourth sprite (`ps_NOT_USED`) | Never used |

## Not there yet

| C++ | Plan |
|---|---|
| Reading the lumps of a level for `BspParts` | An adapter which uses `edge-lump` |
| `plane_move_t`, `light_t`, `button_t`, `force_t`, and `floor_move` and `ceil_move` of sectors | Only the simulation uses them. They come with the code that moves them |
| `cmd`, `in_cmds`, `out_cmds`, `in_tic`, `consistency`, `node`, `builder`, `build_data` of players | Input and network |
| `PFL_Console`, `PFL_Display`, `PFL_Network`, `PFL_Demo` | Who sits at this computer is no business of the simulation |
| `P_ComputeGaps` and the other calculations | So far, `SectorStore` has only those for extrafloors |

## Shape of the level

`edge-bsp` contains everything about a level which never changes after loading. `Bsp::new` checks and calculates it once. Afterwards, it can only be read. The code which loads the level puts it into an `Arc<Bsp>`, and gives it to the simulation, the renderer and the automap. It is not sent as an event.

| C++ | In `Bsp` | Contains |
|---|---|---|
| `line_t`: `v1`, `v2`, `dx`, `dy`, `length`, `bbox`, `slopetype`, `frontsector`, `backsector` | `LineShape` | Where a line is, and the sectors on both sides |
| `sector_t`: `lines`, `linecount`, `subsectors`, and x and y of `sfx_origin` | `SectorShape` | The lines and subsectors of a sector, and its middle |
| `seg_t` | `Seg` | A part of a wall, or an invisible border |
| `subsector_t`: `sector`, `segs`, `deep_ref` | `Subsector` | A convex part of a sector |
| `node_t`, `divline_t`, `root_node` | `Node`, `DividingLine`, `Bsp::root` | The tree |

**Not in it:**

- **`thinglist`**, the objects in each subsector. The simulation, the renderer and the automap each have their own list, because objects move.
- **`nb_sec`**, the sectors at each corner. They depend on the extrafloors, and only the renderer uses them.
- **`validcount`** of lines. Each search has its own list of visited lines.
- **`bbox`** of subsectors. C++ sets it, but does not use it.

**Damaged levels** are a `BspError`. C++ ends the game for some of them, and reads or writes outside of the arrays for others.

## State of the renderer

Some values are only in the renderer, but savegames need them. `Rworld::state` returns them as a `RendererState`, and `Rworld::restore` writes them back:

| C++ | `RendererState` |
|---|---|
| `mobj_t::model_skin`, `dlight` | `robjs` |
| `playerweapon_t::model_skin` | `weapon_skins` |
| `MLF_Mapped` | `seen_lines` |

- **The simulation never sees it.** A savegame contains two separate parts. If that of the renderer is missing or damaged, this is a recoverable error: the player sees a warning, and the game continues without it. If that of the simulation is damaged, loading fails.
- **After loading,** the events come first, because they create the objects (`Map::loaded` and `MobjStore::loaded`). `restore` comes after them.
- **Effects on the view of a player,** such as a gun flash, are not part of it. C++ does not save them either.
- **Smooth movements and gradual changes of models** are not part of it. C++ does not save them either.

### Identifiers in savegames

A savegame contains the `MobjId` of each object, and objects keep it after loading. So both parts can refer to the same object.

A savegame can be damaged, so loading checks the identifiers:

| Check | Error |
|---|---|
| `MobjStore::restore`: each identifier is possible and exists only once | `InvalidId`, `DuplicateId` |
| No object was already removed, and all references between objects lead to an object | `Removed`, `UnknownReference` |
| `Rworld::restore`: objects, players and lines exist in the level, and no object is missing | `UnknownObject`, `MissingObject`, `UnknownPlayer`, `UnknownLine` |
| Skins are from 0 to 9 | `InvalidSkin` |

- **After an error in the simulation,** loading fails and the game before loading is unchanged, because `MobjStore::restore` returns a new store.
- **After an error in the renderer,** the caller shows a warning and continues. `Rworld::restore` checks everything first, so it changes nothing if there is an error. Skins, lights and the automap start as in a new level.
- **Removed objects** are not saved. `MobjStore::saved` leaves out references to them, as C++ does.
- **New objects** never get an identifier from before saving. Empty places start with a higher generation than all saved objects.
- **Players, scripts and sectors** also refer to objects. Their checks come with the code which loads them.

## Automap

`edge-automap` is a layer of its own. It knows neither the simulation nor the renderer:

| Needs | Source |
|---|---|
| Heights, extrafloors, objects, players | Its own copy in `AutomapLevel`, which follows the events. It is much smaller than that of the renderer |
| Walls | `Bsp` |
| Which lines the player has seen | The renderer. The caller passes it to `AutomapLevel::line_colour` for each line |

`AutomapView` has the position, the zoom, the marks and the options. Drawing, keys and messages are still missing.

## Sounds

The simulation starts and stops sounds with events:

| C++ | Event |
|---|---|
| `S_StartFX` | `SoundEvent::Started` with the chosen sound, the source, the position and the flags |
| `S_StopFX` | `SoundEvent::Stopped` with the source |
| `S_StopLevelFX` | `SoundEvent::LevelStopped` |

- **The source** is a map object, a sector, a script or the user interface. C++ uses the address of the position for this.
- **The simulation chooses the sound.** One name in DDF can stand for several sounds. `Sound::choose` takes one of them with `M_Random`, as `LookupEffectDef` in C++, and the event contains only this one (`SoundId`). If `edge-sfx` chose, the players of a network game could hear different things.
- **No choice without sound.** With `-nosound` and in `fast_forward_active`, C++ takes no number from `M_Random`. The simulation must do the same for now, because bots use these numbers too. The recordings of the gameplay tests were made with `-nosound` and three bots.
- **`Sobj` exists only while there is a sound.** `Started` creates it, and `Moved` and `ZChanged` update its position. The events of silent objects are ignored.
- **The category** depends on the player whose view is displayed (`displayplayer`). This is no business of the simulation, so the event says only that a sound belongs to player 2, for example. `edge-sfx` finds the category.
- **The launch sound of a projectile** has two possible sources. If the shooter is the displayed player, it comes from the player, so a new shot can cut off the last one. Otherwise, it moves with the projectile. The event names both (`own_source`), and `edge-sfx` decides. This is to be reviewed later.
- **Own sounds** are always those of the displayed player. For weapons, pickups, jumps and the jetpack, C++ uses `consoleplayer` instead, which differs only while watching another player. This is to be reviewed later.
- **Removed objects** keep their sounds for three seconds, as in C++. A missile which flies into the sky can still be heard. `Robj` is gone at once, and `Stopped` follows when the `Mobj` is deleted.
- **`Sobj` does not know when a sound has ended.** The mixer has to say so with `SobjStore::retain_sounds`.

Choosing and mixing the channels is not part of `edge-sfx` yet.

## Lists

`mobj_t` is part of five linked lists.

| List | In Rust |
|---|---|
| All objects (`next`) | `MobjStore`, with the newest object first as in C++. The order decides who acts first |
| Blockmap (`bnext`) | Not there yet. Part of the map in the simulation |
| Subsector (`snext`) | Not there yet. Both the simulation and the renderer need one |
| Sectors touched (`touch_sectors`) | `touched_sectors`. The opposite direction is part of the map |
| Dynamic lights (`dlnext`) | Not there yet. Only the renderer needs it |

The renderer can build its list of each subsector from `Moved`, which contains the subsector. This event is sent whenever an object is linked again, also at the same position, because the object then becomes the first one of the list.

C++ sometimes changes only `z`, without linking the object again. `set_z` does the same and sends `ZChanged` instead.

## Removal

1. `MobjStore::remove` takes the object out of the list, clears its references and sends `Removed`.
2. The object can still be read for three seconds. Others may refer to it until they think again, as in C++.
3. `MobjStore::delete_removed` deletes it and sends `Stopped`.

C++ also waits until the reference count is 0. This is not necessary with a `MobjId`.

## Tests

`crates/edge-playsim/tests/events.rs` changes objects, sectors, lines and players at random. After each tic, it checks that the renderer, the automap and the status bar have the same values as the simulation, and every `Sobj` the same position as its object. It uses the methods of these structures, not the real simulation, which is not ported yet.
