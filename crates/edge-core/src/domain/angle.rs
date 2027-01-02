/// Binary Angle Measument, BAM (`angle_t`).  A full turn is 2^32.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Angle(pub u32);

impl Angle {
    pub const ZERO: Angle = Angle(0);
    /// `ANG90`
    pub const QUARTER: Angle = Angle(0x4000_0000);
    /// `ANG180`
    pub const HALF: Angle = Angle(0x8000_0000);
    /// `ANG_MAX`
    pub const MAX: Angle = Angle(0xffff_ffff);

    /// `FLOAT_2_ANG`.  Angles outside of 0 to 360 degrees become the same as on
    /// an x86 processor: several turns are like one, and a number which is far
    /// too large becomes 0.
    pub fn from_degrees(degrees: f32) -> Angle {
        let degrees = if degrees < 0.0 { 360.0 + degrees } else { degrees };
        let value = degrees / 360.0 * 4294967296.0;
        let limit = 9223372036854775808.0; // 2^63
        let fits = (-limit..limit).contains(&value);
        Angle(if fits { value as i64 as u32 } else { 0 })
    }

    /// `ANG_2_FLOAT`
    pub fn to_degrees(self) -> f32 {
        self.0 as f32 * 360.0 / 4294967296.0
    }

    /// The direction from one point to another (`R_PointToAngle`).  It is 0 if both
    /// are the same.
    pub fn between(x1: f32, y1: f32, x2: f32, y2: f32) -> Angle {
        let (x, y) = (x2 - x1, y2 - y1);
        if x == 0.0 && y == 0.0 {
            return Angle::ZERO;
        }
        let three_quarters = Angle(0xc000_0000);
        let (width, height) = (x.abs(), y.abs());
        // the angle to the nearest axis, which is at most 45 degrees
        let (near_x, rest) = if width > height {
            (true, Angle::arc_tangent(height / width).0)
        } else {
            (false, Angle::arc_tangent(width / height).0)
        };
        Angle(match (x >= 0.0, y >= 0.0, near_x) {
            // octant 0
            (true, true, true) => rest,
            // octant 1
            (true, true, false) => Angle::QUARTER.0 - 1 - rest,
            // octant 2
            (false, true, false) => Angle::QUARTER.0 + rest,
            // octant 3
            (false, true, true) => Angle::HALF.0 - 1 - rest,
            // octant 4
            (false, false, true) => Angle::HALF.0 + rest,
            // octant 5
            (false, false, false) => three_quarters.0 - 1 - rest,
            // octant 7
            (true, false, false) => three_quarters.0 + rest,
            // octant 8
            //
            // -ACB- 1999/09/27 Fixed MSVC Compiler warning
            (true, false, true) => 0u32.wrapping_sub(rest),
        })
    }

    /// `M_ATan`
    pub fn arc_tangent(slope: f32) -> Angle {
        let half = Angle::HALF.0 as f32;
        Angle((f64::from(half * slope.atan()) / std::f64::consts::PI) as i64 as u32)
    }

    /// `M_Sin`
    pub fn sine(self) -> f32 {
        self.radians().sin() as f32
    }

    /// `M_Cos`
    pub fn cosine(self) -> f32 {
        self.radians().cos() as f32
    }

    /// `M_Tan`
    pub fn tangent(self) -> f32 {
        self.radians().tan() as f32
    }

    fn radians(self) -> f64 {
        f64::from(self.0) * std::f64::consts::PI / f64::from(Angle::HALF.0)
    }
}
