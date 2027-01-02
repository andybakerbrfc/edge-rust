//! Bounding boxes, each stored as four numbers.
//!
//! A translation of `cpp/src/m_bbox.cc`, for the C++ code which still uses it.
//! `M_CopyBox` and `M_UnionBox` were not called, so they are left out.

#![allow(non_snake_case)]

// Bounding box coordinate storage.
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

// Bounding box functions.

/// An empty box, which grows with each point.
#[unsafe(no_mangle)]
pub extern "C" fn M_ClearBox(bbox: &mut [f32; 4]) {
    bbox[BOXTOP] = -f32::MAX;
    bbox[BOXRIGHT] = -f32::MAX;
    bbox[BOXBOTTOM] = f32::MAX;
    bbox[BOXLEFT] = f32::MAX;
}

#[unsafe(no_mangle)]
pub extern "C" fn M_AddToBox(bbox: &mut [f32; 4], x: f32, y: f32) {
    if x < bbox[BOXLEFT] {
        bbox[BOXLEFT] = x;
    }
    if x > bbox[BOXRIGHT] {
        bbox[BOXRIGHT] = x;
    }
    if y < bbox[BOXBOTTOM] {
        bbox[BOXBOTTOM] = y;
    }
    if y > bbox[BOXTOP] {
        bbox[BOXTOP] = y;
    }
}
