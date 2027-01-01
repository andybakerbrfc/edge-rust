/// A rectangle of the map.
pub(super) struct Bbox {
    pub(super) minx: i32,
    pub(super) miny: i32,
    pub(super) maxx: i32,
    pub(super) maxy: i32,
}

impl Bbox {
    /// Contains nothing.
    pub(super) fn empty() -> Bbox {
        Bbox {
            minx: i32::from(i16::MAX),
            miny: i32::from(i16::MAX),
            maxx: i32::from(i16::MIN),
            maxy: i32::from(i16::MIN),
        }
    }

    /// Makes it large enough for a line.
    pub(super) fn add(&mut self, (x1, y1): (f64, f64), (x2, y2): (f64, f64)) {
        self.minx = self.minx.min(x1.min(x2).floor() as i32);
        self.miny = self.miny.min(y1.min(y2).floor() as i32);
        self.maxx = self.maxx.max(x1.max(x2).ceil() as i32);
        self.maxy = self.maxy.max(y1.max(y2).ceil() as i32);
    }
}
