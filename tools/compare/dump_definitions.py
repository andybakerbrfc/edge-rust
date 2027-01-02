"""Writes all definitions of DDF and scripts of RTS which are in the memory of EDGE to
a file.

Runs inside gdb, with a program which has debug information:

    CARGO_PROFILE_RELEASE_DEBUG=true cargo build --release
    DUMP=definitions.txt gdb -batch -x tools/compare/dump_definitions.py \
        --args target/release/edge -iwad DOOM2.WAD -warp MAP01

Two programs which read the same files must write the same text.  Pointers are
replaced by the names of what they point to, and floating point numbers by their
bits.
"""

import os
import re
import struct

import gdb

# the class of the objects in each list
LISTS = {
    "animdefs": "animdef_c",
    "atkdefs": "atkdef_c",
    "colourmaps": "colourmap_c",
    "fontdefs": "fontdef_c",
    "gamedefs": "gamedef_c",
    "imagedefs": "imagedef_c",
    "mapdefs": "mapdef_c",
    "linetypes": "linetype_c",
    "sectortypes": "sectortype_c",
    "playlist": "pl_entry_c",
    "sfxdefs": "sfxdef_c",
    "styledefs": "styledef_c",
    "switchdefs": "switchdef_c",
    "mobjtypes": "mobjtype_c",
    "weapondefs": "weapondef_c",
}
# the class of the objects in lists which are inside other definitions
INNER_LISTS = {
    "wi_animdef_container_c": "wi_animdef_c",
    "wi_framedef_container_c": "wi_framedef_c",
    "wi_mapposdef_container_c": "wi_mapposdef_c",
}
# names which were looked up already
OLD_NAMES = {"blood_ref", "respawneffect_ref"}
# never initialised by C++, and never used
UNUSED = {"crush"}
NAMED = {name for name in LISTS.values()}
# computed later, when they are needed
SCRIPT_CACHES = {"cache_state", "cached_info", "cached_sector", "cached_scr"}
CACHES = OLD_NAMES | UNUSED | SCRIPT_CACHES | {"cache", "cache_data", "analysis", "font_colour"}

# the type of the parameter of each action
ATTACK = "P_ActMeleeAttack P_ActRangeAttack P_ActSpareAttack A_WeaponShoot A_WeaponEject A_WeaponShootSA"
SOUND = "P_ActPlaySound A_WeaponPlaySound"
THING = "P_ActDropItem P_ActSpawn"
PAIR = "P_ActActivateLineType P_ActDLightRandom"
FLOAT = """P_ActTransSet P_ActTransFade P_ActTransMore P_ActTransLess P_ActTransAlternate
    P_ActMlookFace P_ActMlookTurn P_ActMoveFwd P_ActMoveRight P_ActMoveUp A_WeaponKick
    A_WeaponTransSet A_WeaponTransFade P_ActJump A_WeaponJump"""

# the type of the parameter of each action in a script
SCRIPT_PARAMETERS = {
    "RAD_ActTip": "s_tip_t",
    "RAD_ActTipProps": "s_tip_prop_t",
    "RAD_ActSpawnThing": "s_thing_t",
    "RAD_ActPlaySound": "s_sound_t",
    "RAD_ActChangeMusic": "s_music_t",
    "RAD_ActChangeTex": "s_changetex_t",
    "RAD_ActMoveSector": "s_movesector_t",
    "RAD_ActLightSector": "s_lightsector_t",
    "RAD_ActEnableScript": "s_enabler_t",
    "RAD_ActActivateLinetype": "s_lineactivator_t",
    "RAD_ActUnblockLines": "s_lineunblocker_t",
    "RAD_ActBlockLines": "s_lineunblocker_t",
    "RAD_ActJump": "s_jump_t",
    "RAD_ActDamagePlayers": "s_damagep_t",
    "RAD_ActHealPlayers": "s_healp_t",
    "RAD_ActArmourPlayers": "s_armour_t",
    "RAD_ActBenefitPlayers": "s_benefit_t",
    "RAD_ActDamageMonsters": "s_damage_monsters_t",
    "RAD_ActThingEvent": "s_thing_event_t",
    "RAD_ActSkill": "s_skill_t",
    "RAD_ActGotoMap": "s_gotomap_t",
    "RAD_ActExitLevel": "s_exit_t",
    "RAD_ActShowMenu": "s_show_menu_t",
    "RAD_ActMenuStyle": "s_menu_style_t",
    "RAD_ActJumpOn": "s_jump_on_t",
    "RAD_ActWaitUntilDead": "s_wait_until_dead_s",
}
SCRIPT_LISTS = ("s_ondeath_s", "s_onheight_s", "condition_check_s", "rts_path_s")

shared = {}


def parameter_type(name):
    """The type of C++, or that of Rust if no C++ code uses it any more."""
    for candidate in (name, f"edge::play::rad_defs::{re.sub('_s$', '_t', name)}"):
        try:
            return gdb.lookup_type(candidate)
        except gdb.error:
            pass
    raise ValueError(f"no type {name}")


def text(pointer):
    if int(pointer) == 0:
        return "NULL"
    return repr(pointer.cast(gdb.lookup_type("char").pointer()).string("latin-1"))


def number(value, size):
    """The bits of a number, so that equal texts mean equal numbers."""
    return struct.pack("<f" if size == 4 else "<d", float(value)).hex() + f" ({float(value):g})"


def list_entries(array):
    """The pointers in an epi::array_c."""
    count = int(array["array_entries"])
    data = array["array"].cast(gdb.lookup_type("void").pointer().pointer())
    return [data[i] for i in range(count)]


def base_class(value, name):
    for field in value.type.strip_typedefs().fields():
        if field.is_base_class:
            if str(field.type) == name:
                return value[field]
            found = base_class(value[field], name)
            if found is not None:
                return found
    return None


def reference(value, target):
    if int(value) == 0:
        return "NULL"
    definition = value.dereference()
    if target in ("linetype_c", "sectortype_c", "pl_entry_c"):
        return f"{target} {int(definition['number'])}"
    return f"{target} {text(definition['name']['data'])}"


def chain(pointer):
    """A linked list.  Definitions can share one."""
    if int(pointer) == 0:
        return "NULL"
    address = int(pointer)
    if address in shared:
        return f"list {shared[address]}"
    shared[address] = len(shared)
    entries = []
    while int(pointer) != 0:
        entry = pointer.dereference()
        entries.append(show(entry, skip={"next"}))
        pointer = entry["next"]
    return f"list {shared[address]} [" + ", ".join(entries) + "]"


def show(value, skip=frozenset()):
    kind = value.type.strip_typedefs().unqualified()
    name = str(kind)
    if kind.code == gdb.TYPE_CODE_FLT:
        return number(value, kind.sizeof)
    if kind.code in (gdb.TYPE_CODE_INT, gdb.TYPE_CODE_ENUM, gdb.TYPE_CODE_BOOL, gdb.TYPE_CODE_CHAR):
        return str(int(value))
    if kind.code == gdb.TYPE_CODE_ARRAY:
        first, last = kind.range()
        return "[" + ", ".join(show(value[i]) for i in range(first, last + 1)) + "]"
    if kind.code == gdb.TYPE_CODE_PTR:
        target = str(kind.target().strip_typedefs().unqualified())
        if target.startswith("edge::"):
            # a pointer in a structure of Rust, to one which C++ has too
            target = re.sub("_t$", "_s", target.split("::")[-1])
            value = value.cast(gdb.lookup_type(target).pointer())
        if target in NAMED:
            return reference(value, target)
        if target in ("benefit_s", "pickup_effect_c", "fontpatch_c") + SCRIPT_LISTS:
            return chain(value)
        if target == "sfx_s":
            if int(value) == 0:
                return "NULL"
            count = int(value["num"])
            sounds = value["sounds"][0].address
            return "sounds " + str([int(sounds[i]) for i in range(count)])
        if target in ("char", "i8"):  # i8 is the char of Rust
            return text(value)
        raise ValueError(f"pointer to {target}")
    if name == "epi::strent_c":
        return text(value["data"])
    if name == "lumpname_c":
        return text(value["data"][0].address)
    if name == "epi::strlist_c":
        return "[" + ", ".join(text(entry) for entry in list_entries(value)) + "]"
    if name in INNER_LISTS:
        pointer = gdb.lookup_type(INNER_LISTS[name]).pointer()
        entries = [show(entry.cast(pointer).dereference()) for entry in list_entries(value)]
        return "[" + ", ".join(entries) + "]"
    if name.startswith("std::vector") or name.startswith("std::__debug::vector"):
        start, end = value["_M_impl"]["_M_start"], value["_M_impl"]["_M_finish"]
        return "[" + ", ".join(show(start[i]) for i in range(int(end - start))) + "]"
    if kind.code == gdb.TYPE_CODE_UNION:
        return show(value["type"])
    parts = []
    for field in kind.fields():
        if field.name in skip or field.name in CACHES or not hasattr(field, "bitpos"):
            continue
        if field.is_base_class:
            parts.append(show(value[field]))
        else:
            parts.append(f"{field.name}={show(value[field])}")
    return "{" + ", ".join(parts) + "}"


def parameter(state, action):
    pointer = state["action_par"]
    if int(pointer) == 0:
        return "NULL"

    def read(name, count=1):
        values = pointer.cast(gdb.lookup_type(name).pointer())
        return ", ".join(show(values[i]) for i in range(count))

    if action in ATTACK.split():
        return reference(pointer.cast(gdb.lookup_type("atkdef_c").pointer()), "atkdef_c")
    if action in SOUND.split():
        return show(pointer.cast(gdb.lookup_type("sfx_s").pointer()))
    if action in THING.split():
        return read("mobj_strref_c")
    if action in PAIR.split():
        return read("int", 2)
    if action in FLOAT.split():
        return read("float")
    if action == "P_ActBecome":
        return read("act_become_info_s")
    return read("int")


def strings(vector):
    start, end = vector["_M_impl"]["_M_start"], vector["_M_impl"]["_M_finish"]
    return [start[i]["_M_dataplus"]["_M_p"].string("latin-1") for i in range(int(end - start))]


def dump(out):
    # weapons in lists of benefits
    plain_show = globals()["show"]

    def show_with_weapons(value, skip=frozenset()):
        kind = str(value.type.strip_typedefs().unqualified())
        if kind == "condition_check_s" and int(value["cond_type"]) == int(gdb.parse_and_eval("COND_Weapon")):
            rest = plain_show(value, skip | {"sub"})
            return rest + " of " + reference(value["sub"]["weap"], "weapondef_c")
        if kind in ("benefit_s", "pickup_effect_c") and "next" in skip:
            prefix = "BENEFIT_Weapon" if kind == "benefit_s" else "PUFX_SwitchWeapon"
            kinds = {f.name: f.enumval for f in value["type"].type.strip_typedefs().fields()}
            if int(value["type"]) == kinds[prefix]:
                rest = plain_show(value, skip | {"sub"})
                return rest + " of " + reference(value["sub"]["weap"], "weapondef_c")
        return plain_show(value, skip)

    globals()["show"] = show_with_weapons

    for name, kind in LISTS.items():
        pointer = gdb.lookup_type(kind).pointer()
        entries = list_entries(gdb.parse_and_eval(name))
        out.write(f"== {name}: {len(entries)}\n")
        for index, entry in enumerate(entries):
            definition = entry.cast(pointer).dereference()
            for field in definition.type.fields():
                if field.name in CACHES or not hasattr(field, "bitpos"):
                    continue
                value = definition[field]
                # the thing of an attack is in no list
                if field.name == "atk_mobj" and int(value) != 0:
                    value = value.dereference()
                out.write(f"{name}[{index}].{field.name} = {show(value)}\n")

    for name in ("ddf_sprite_names", "ddf_model_names"):
        out.write(f"== {name}: {strings(gdb.parse_and_eval(name))}\n")

    states = gdb.parse_and_eval("states")
    count = int(gdb.parse_and_eval("num_states"))
    out.write(f"== states: {count}\n")
    for index in range(count):
        state = states[index]
        # functions in Rust have the names of their modules in front
        action = re.search(r"<(?:\w+::)*(\w+)", str(state["action"]))
        action = action.group(1) if action else "NULL"
        fields = [
            f"{field.name}={show(state[field])}"
            for field in state.type.strip_typedefs().fields()
            if field.name not in ("action", "action_par")
        ]
        out.write(f"state {index}: {action}({parameter(state, action)}) {', '.join(fields)}\n")

    language = gdb.parse_and_eval("language")
    box = lambda value: [
        text(value["strs"][i]) for i in range(int(value["numstrs"]))
    ]
    choices, references = box(language["choices"]), box(language["refs"])
    # upper and lower case make no difference
    references = [name.lower() for name in references]
    out.write(f"== languages: {choices}, current {int(language['current'])}\n")
    for index in range(len(choices)):
        for name, value in zip(references, box(language["values"][index])):
            out.write(f"language {index} {name} = {value}\n")

    dump_scripts(out)


def dump_scripts(out):
    script = gdb.parse_and_eval("r_scripts")
    count = 0
    while int(script) != 0:
        for field in script.dereference().type.strip_typedefs().fields():
            if field.name not in ("next", "prev", "first_state", "last_state"):
                out.write(f"script {count}.{field.name} = {show(script[field.name])}\n")
        state, before = script["first_state"], 0
        while int(state) != 0:
            action = re.search(r"<(?:\w+::)*(\w+)", str(state["action"])).group(1)
            kind = SCRIPT_PARAMETERS.get(action)
            param = "NULL"
            if kind:
                param = show(state["param"].cast(parameter_type(kind).pointer()).dereference())
            elif int(state["param"]) != 0:
                param = "unexpected"
            if int(state["prev"]) != before:
                raise ValueError("wrong order of states")
            out.write(f"script {count} {action}({param}) tics={int(state['tics'])} label={text(state['label'])}\n")
            before, state = int(state), state["next"]
        if int(script["last_state"]) != before:
            raise ValueError("wrong last state")
        count += 1
        script = script["next"]
    out.write(f"== scripts: {count}\n")


gdb.execute("set pagination off")
gdb.execute("set print elements 0")
gdb.execute("handle all nostop noprint pass")
gdb.execute("break P_Init")
gdb.execute("run")
gdb.execute("set language c++")
if gdb.selected_inferior().pid == 0:
    raise SystemExit("the program ended before its definitions were complete")
with open(os.environ["DUMP"], "w", encoding="utf-8") as out:
    dump(out)
gdb.execute("kill")
