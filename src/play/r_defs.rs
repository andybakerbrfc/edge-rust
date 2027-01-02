//! Refresh/rendering module, shared data struct definitions: the level.
//!
//! The same structures as in `cpp/src/r_defs.h`, where their comments are until
//! no C++ code uses them any more.

#![allow(non_camel_case_types)]

use std::ffi::{c_int, c_uint};

use crate::m_math::{angle_t, vec2_t};
use crate::play::ddf::line::{extrafloordef_c, linetype_c, sectortype_c};
use crate::play::layout;
use crate::play::ddf::colormap::colourmap_c;
use crate::play::opaque::image_c;
use crate::play::p_maputl::slider_move_t;
use crate::play::p_mobj::mobj_t;
use crate::play::p_plane::plane_move_t;

/// The origin of a sound.
pub type position_c = vec3_t;

/// Partition line.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct divline_t {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
}

pub const SECLIST_MAX: usize = 11;

/// The sectors which touch a vertex.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct vertex_seclist_t {
    pub num: u16,
    pub sec: [u16; SECLIST_MAX],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vec3_t {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

/// A thing in or touching a sector, in a list of both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct touch_node_t {
    pub mo: *mut mobj_t,
    pub mo_next: *mut touch_node_t,
    pub mo_prev: *mut touch_node_t,
    pub sec: *mut sector_t,
    pub sec_next: *mut touch_node_t,
    pub sec_prev: *mut touch_node_t,
}

/// Stores the properties that affect each vertical region.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct region_properties_t {
    pub lightlevel: c_int,
    pub colourmap: *const colourmap_c,
    pub r#type: c_int,
    pub special: *const sectortype_c,
    pub gravity: f32,
    pub friction: f32,
    pub viscosity: f32,
    pub drag: f32,
    pub push: vec3_t,
}

/// Stores the texturing information about a single "surface", which is
/// either a wall part or a ceiling/floor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct surface_t {
    pub image: *const image_c,
    pub translucency: f32,
    pub x_mat: vec2_t,
    pub y_mat: vec2_t,
    pub offset: vec2_t,
    pub scroll: vec2_t,
    pub override_p: *mut region_properties_t,
}

/// Stores information about a single extrafloor within a sector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct extrafloor_t {
    pub higher: *mut extrafloor_t,
    pub lower: *mut extrafloor_t,
    pub sector: *mut sector_t,
    pub top_h: f32,
    pub bottom_h: f32,
    pub top: *mut surface_t,
    pub bottom: *mut surface_t,
    pub p: *mut region_properties_t,
    pub ef_info: *const extrafloordef_c,
    pub ef_line: *mut line_t,
    pub ctrl_next: *mut extrafloor_t,
}

/// Vertical gap between a floor & a ceiling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct vgap_t {
    pub f: f32,
    pub c: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct slope_plane_t {
    pub x1: f32,
    pub y1: f32,
    pub dz1: f32,
    pub x2: f32,
    pub y2: f32,
    pub dz2: f32,
}

/// The SECTORS record, at runtime.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct sector_t {
    pub f_h: f32,
    pub c_h: f32,
    pub floor: surface_t,
    pub ceil: surface_t,
    pub props: region_properties_t,
    pub tag: c_int,
    pub exfloor_max: i16,
    pub exfloor_used: i16,
    pub exfloor_first: *mut extrafloor_t,
    pub bottom_ef: *mut extrafloor_t,
    pub top_ef: *mut extrafloor_t,
    pub bottom_liq: *mut extrafloor_t,
    pub top_liq: *mut extrafloor_t,
    pub p: *mut region_properties_t,
    pub f_slope: *mut slope_plane_t,
    pub c_slope: *mut slope_plane_t,
    pub control_floors: *mut extrafloor_t,
    pub floor_move: *mut plane_move_t,
    pub ceil_move: *mut plane_move_t,
    pub soundtraversed: c_int,
    pub sound_player: c_int,
    pub sfx_origin: position_c,
    pub linecount: c_int,
    pub lines: *mut *mut line_t,
    pub touch_things: *mut touch_node_t,
    pub glow_things: *mut mobj_t,
    pub sky_h: f32,
    pub max_gaps: i16,
    pub sight_gap_num: i16,
    pub sight_gaps: *mut vgap_t,
    pub validcount: c_int,
    pub tag_next: *mut sector_t,
    pub tag_prev: *mut sector_t,
    pub subsectors: *mut subsector_t,
}

/// The SideDef.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct side_t {
    pub top: surface_t,
    pub middle: surface_t,
    pub bottom: surface_t,
    pub sector: *mut sector_t,
    pub midmask_offset: f32,
}

/// LINEDEF
#[repr(C)]
#[derive(Clone, Copy)]
pub struct line_t {
    pub v1: *mut vec2_t,
    pub v2: *mut vec2_t,
    pub dx: f32,
    pub dy: f32,
    pub length: f32,
    pub flags: c_int,
    pub tag: c_int,
    pub count: c_int,
    pub special: *const linetype_c,
    pub side: [*mut side_t; 2],
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
    pub bbox: [f32; 4],
    pub slopetype: c_int,
    pub validcount: c_int,
    pub blocked: bool,
    pub max_gaps: i16,
    pub gap_num: i16,
    pub gaps: *mut vgap_t,
    pub slide_door: *const linetype_c,
    pub slider_move: *mut slider_move_t,
    pub portal_pair: *mut line_t,
}

/// A list of LineSegs, indicating the visible walls that define all sides of a
/// convex BSP leaf.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct subsector_t {
    pub sec_next: *mut subsector_t,
    pub sector: *mut sector_t,
    pub segs: *mut seg_t,
    pub thinglist: *mut mobj_t,
    pub bbox: *mut f32,
    pub deep_ref: *mut sector_t,
}

/// Defines part of a wall that faces inwards on a convex BSP leaf.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct seg_t {
    pub v1: *mut vec2_t,
    pub v2: *mut vec2_t,
    pub angle: angle_t,
    pub length: f32,
    pub sub_next: *mut seg_t,
    pub partner: *mut seg_t,
    pub front_sub: *mut subsector_t,
    pub back_sub: *mut subsector_t,
    pub miniseg: bool,
    pub offset: f32,
    pub sidedef: *mut side_t,
    pub linedef: *mut line_t,
    pub side: c_int,
    pub frontsector: *mut sector_t,
    pub backsector: *mut sector_t,
    pub nb_sec: [*mut vertex_seclist_t; 2],
}

/// BSP node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_t {
    pub div: divline_t,
    pub div_len: f32,
    pub children: [c_uint; 2],
    pub bbox: [[f32; 4]; 2],
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(vec3_t: 12 {
    x: 0,
    y: 4,
    z: 8,
});
layout!(touch_node_t: 48 {
    mo: 0,
    mo_next: 8,
    mo_prev: 16,
    sec: 24,
    sec_next: 32,
    sec_prev: 40,
});
layout!(region_properties_t: 64 {
    lightlevel: 0,
    colourmap: 8,
    r#type: 16,
    special: 24,
    gravity: 32,
    friction: 36,
    viscosity: 40,
    drag: 44,
    push: 48,
});
layout!(surface_t: 56 {
    image: 0,
    translucency: 8,
    x_mat: 12,
    y_mat: 20,
    offset: 28,
    scroll: 36,
    override_p: 48,
});
layout!(extrafloor_t: 80 {
    higher: 0,
    lower: 8,
    sector: 16,
    top_h: 24,
    bottom_h: 28,
    top: 32,
    bottom: 40,
    p: 48,
    ef_info: 56,
    ef_line: 64,
    ctrl_next: 72,
});
layout!(vgap_t: 8 {
    f: 0,
    c: 4,
});
layout!(slope_plane_t: 24 {
    x1: 0,
    y1: 4,
    dz1: 8,
    x2: 12,
    y2: 16,
    dz2: 20,
});
layout!(sector_t: 376 {
    f_h: 0,
    c_h: 4,
    floor: 8,
    ceil: 64,
    props: 120,
    tag: 184,
    exfloor_max: 188,
    exfloor_used: 190,
    exfloor_first: 192,
    bottom_ef: 200,
    top_ef: 208,
    bottom_liq: 216,
    top_liq: 224,
    p: 232,
    f_slope: 240,
    c_slope: 248,
    control_floors: 256,
    floor_move: 264,
    ceil_move: 272,
    soundtraversed: 280,
    sound_player: 284,
    sfx_origin: 288,
    linecount: 300,
    lines: 304,
    touch_things: 312,
    glow_things: 320,
    sky_h: 328,
    max_gaps: 332,
    sight_gap_num: 334,
    sight_gaps: 336,
    validcount: 344,
    tag_next: 352,
    tag_prev: 360,
    subsectors: 368,
});
layout!(side_t: 184 {
    top: 0,
    middle: 56,
    bottom: 112,
    sector: 168,
    midmask_offset: 176,
});
layout!(line_t: 144 {
    v1: 0,
    v2: 8,
    dx: 16,
    dy: 20,
    length: 24,
    flags: 28,
    tag: 32,
    count: 36,
    special: 40,
    side: 48,
    frontsector: 64,
    backsector: 72,
    bbox: 80,
    slopetype: 96,
    validcount: 100,
    blocked: 104,
    max_gaps: 106,
    gap_num: 108,
    gaps: 112,
    slide_door: 120,
    slider_move: 128,
    portal_pair: 136,
});
layout!(subsector_t: 48 {
    sec_next: 0,
    sector: 8,
    segs: 16,
    thinglist: 24,
    bbox: 32,
    deep_ref: 40,
});
layout!(seg_t: 120 {
    v1: 0,
    v2: 8,
    angle: 16,
    length: 20,
    sub_next: 24,
    partner: 32,
    front_sub: 40,
    back_sub: 48,
    miniseg: 56,
    offset: 60,
    sidedef: 64,
    linedef: 72,
    side: 80,
    frontsector: 88,
    backsector: 96,
    nb_sec: 104,
});
layout!(node_t: 60 {
    div: 0,
    div_len: 16,
    children: 20,
    bbox: 28,
});
