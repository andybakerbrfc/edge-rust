use crate::domain::flag_set::flag_set;
use crate::domain::surface::replace;
use crate::domain::{LineId, LineTypeId, SectorId, SurfaceAppearance, SurfaceEvent};

/// A part of a wall with its own texture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WallPart {
    Top,
    Middle,
    Bottom,
}

/// What the renderer needs to know of a side of a line (`side_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct SideAppearance {
    pub top: SurfaceAppearance,
    pub middle: SurfaceAppearance,
    pub bottom: SurfaceAppearance,
    /// Sector the SideDef is facing.  It never changes.
    pub sector: SectorId,
    /// midmasker Y offset.  It never changes.
    pub middle_offset: f32,
}

/// Everything that both the simulation and the renderer know about a line.
#[derive(Clone, Debug, PartialEq)]
pub struct LineAppearance {
    /// Only those of [`MapLineFlags::VISIBLE`].
    pub flags: MapLineFlags,
    /// The colours and the kind of a mirror or portal (`special`).
    pub line_type: Option<LineTypeId>,
    /// Visual appearance: SideDefs.
    /// side\[1\] will be `None` if one sided.
    pub sides: [Option<SideAppearance>; 2],
    /// whether this linedef is "blocking" for rendering purposes.
    /// Always true for 1s lines.  Always false when both sides of the
    /// line reference the same sector.
    pub blocked: bool,
    /// The type of sliding door this is, also when it is closed (`slide_door`).
    pub sliding_door: Option<LineTypeId>,
    /// current distance the sliding door has opened, or 0 if it does not move
    pub opening: f32,
    /// What can be seen through this line is at the other one (`portal_pair`).
    pub portal: Option<LineId>,
}

/// A change of a line which can be seen.
///
/// The values are always the new ones, not differences.
#[derive(Clone, Debug, PartialEq)]
pub enum LineEvent {
    /// `side` is 0 (right) or 1 (left).
    SurfaceChanged { side: usize, part: WallPart, change: SurfaceEvent },
    FlagsChanged(MapLineFlags),
    TypeChanged(Option<LineTypeId>),
    BlockedChanged(bool),
    SlidingDoorChanged(Option<LineTypeId>),
    /// A sliding door is open this far.
    Opened(f32),
    PortalLinked(Option<LineId>),
}

impl SideAppearance {
    pub fn surface(&self, part: WallPart) -> &SurfaceAppearance {
        match part {
            WallPart::Top => &self.top,
            WallPart::Middle => &self.middle,
            WallPart::Bottom => &self.bottom,
        }
    }

    fn surface_mut(&mut self, part: WallPart) -> &mut SurfaceAppearance {
        match part {
            WallPart::Top => &mut self.top,
            WallPart::Middle => &mut self.middle,
            WallPart::Bottom => &mut self.bottom,
        }
    }
}

impl LineAppearance {
    /// A line which is not a door or a portal.
    pub fn new(flags: MapLineFlags, sides: [Option<SideAppearance>; 2]) -> LineAppearance {
        LineAppearance {
            flags: flags.visible(),
            line_type: None,
            blocked: sides[1].is_none(),
            sides,
            sliding_door: None,
            opening: 0.0,
            portal: None,
        }
    }

    /// Makes the change.  The result is false if this makes no difference, so that
    /// there is no need to tell others.  This is also the case if the line does not
    /// have this side.
    pub fn apply(&mut self, event: &LineEvent) -> bool {
        match event {
            LineEvent::SurfaceChanged { side, part, change } => match &mut self.sides[*side] {
                Some(side) => side.surface_mut(*part).apply(change),
                None => false,
            },
            LineEvent::FlagsChanged(flags) => replace(&mut self.flags, *flags),
            LineEvent::TypeChanged(line_type) => replace(&mut self.line_type, *line_type),
            LineEvent::BlockedChanged(blocked) => replace(&mut self.blocked, *blocked),
            LineEvent::SlidingDoorChanged(door) => replace(&mut self.sliding_door, *door),
            LineEvent::Opened(opening) => replace(&mut self.opening, *opening),
            LineEvent::PortalLinked(portal) => replace(&mut self.portal, *portal),
        }
    }
}

flag_set! {
    /// LineDef attributes. (`lineflag_e`)
    ///
    /// Those of line types are [`LineFlags`](crate::domain::LineFlags).
    MapLineFlags {
        /// Solid, is an obstacle.
        BLOCKING = 0x0001;
        /// Blocks monsters only.
        BLOCK_MONSTERS = 0x0002;
        /// Backside will not be present at all if not two sided.
        TWO_SIDED = 0x0004;

        // If a texture is pegged, the texture will have
        // the end exposed to air held constant at the
        // top or bottom of the texture (stairs or pulled
        // down things) and will move with a height change
        // of one of the neighbor sectors.
        // Unpegged textures allways have the first row of
        // the texture at the top pixel of the line for both
        // top and bottom textures (use next to windows).

        /// upper texture unpegged
        UPPER_UNPEGGED = 0x0008;
        /// lower texture unpegged
        LOWER_UNPEGGED = 0x0010;
        /// In AutoMap: don't map as two sided: IT'S A SECRET!
        SECRET = 0x0020;
        /// Sound rendering: don't let sound cross two of these.
        SOUND_BLOCK = 0x0040;
        /// Don't draw on the automap at all.
        DONT_DRAW = 0x0080;
        /// Set if already seen, thus drawn in automap.
        ///
        /// Here, this is only the value from the level file.  Afterwards, the
        /// renderer keeps track of it.
        MAPPED = 0x0100;
        /// -AJA- 1999/08/16: This one is from Boom. Allows multiple lines to
        ///       be pushed simultaneously.
        PASS_THRU = 0x0200;
        // -AJA- These two from XDoom.
        SHOOT_BLOCK = 0x0800;
        SIGHT_BLOCK = 0x1000;
        // ----- internal flags -----
        MIRROR = 1 << 16;
    }
}

impl MapLineFlags {
    /// The flags which the renderer and the automap use.
    pub const VISIBLE: MapLineFlags = MapLineFlags::UPPER_UNPEGGED
        .and(MapLineFlags::LOWER_UNPEGGED)
        .and(MapLineFlags::SECRET)
        .and(MapLineFlags::DONT_DRAW)
        .and(MapLineFlags::MAPPED)
        .and(MapLineFlags::MIRROR);

    /// The flags as they are in the level file.
    pub const fn from_bits(bits: u32) -> MapLineFlags {
        MapLineFlags(bits)
    }

    /// Only those of [`VISIBLE`](MapLineFlags::VISIBLE).
    pub const fn visible(self) -> MapLineFlags {
        MapLineFlags(self.0 & MapLineFlags::VISIBLE.0)
    }
}
