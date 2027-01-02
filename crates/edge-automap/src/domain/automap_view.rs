use edge_bsp::domain::{Bounds, Point};

use crate::domain::AutomapOptions;

/// `AM_NUMMARKPOINTS`
const MARK_COUNT: usize = 9;

/// A mark with this x coordinate is not shown.
const NO_MARK_X: f32 = -777.0;

/// scale on entry (`INIT_MSCALE`)
const START_SCALE: f32 = 4.0;
const MAX_SCALE: f32 = 200.0;

/// Which part of the level the automap shows, and how.
#[derive(Clone, Debug, PartialEq)]
pub struct AutomapView {
    active: bool,
    /// The level has not been shown since [`AutomapView::stop`].
    stopped: bool,
    pub options: AutomapOptions,
    /// How far the cheat is: 1 shows all walls, 2 also all things (`cheating`).
    cheat: u8,
    /// location on map which the map is centred on
    centre: Point,
    /// relative scaling: 1.0 = map fits the on-screen area,
    ///                   2.0 = map is twice as big
    ///                   8.0 = map is eight times as big
    scale: f32,
    /// how far the window pans each tic (map coords)
    panning: Point,
    /// how far the window zooms in each tic (map coords)
    zooming: Option<f32>,
    /// where the points are
    marks: [Option<Point>; MARK_COUNT],
    /// next point to be assigned
    next_mark: usize,
}

impl AutomapView {
    /// `bounds` is the box around the level.
    pub fn new(bounds: &Bounds) -> AutomapView {
        AutomapView {
            active: false,
            stopped: true,
            options: AutomapOptions::default(),
            cheat: 0,
            centre: bounds.middle(),
            scale: START_SCALE,
            panning: Point::default(),
            zooming: None,
            marks: [None; MARK_COUNT],
            next_mark: 0,
        }
    }

    /// Another level was loaded (`AM_InitLevel`).  The options stay the same.
    pub fn start_level(&mut self, bounds: &Bounds) {
        self.clear_marks();
        self.centre = bounds.middle();
        self.scale = START_SCALE;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    /// `AM_Show`
    pub fn show(&mut self, bounds: &Bounds) {
        self.active = true;
        if self.stopped {
            self.start_level(bounds);
            self.stopped = false;
            self.stand_still();
        }
    }

    /// The player closes the automap (`AM_Hide`).
    pub fn hide(&mut self) {
        self.active = false;
        self.stand_still();
    }

    /// Called to force the automap to quit
    /// if the level is completed while it is up. (`AM_Stop`)
    pub fn stop(&mut self) {
        self.hide();
        self.stopped = true;
    }

    fn stand_still(&mut self) {
        self.panning = Point::default();
        self.zooming = None;
    }

    pub fn centre(&self) -> Point {
        self.centre
    }

    /// Shows this place, if the automap follows the player (part of `AM_Drawer`).
    pub fn follow(&mut self, focus: Point) {
        if self.options.follow {
            self.centre = focus;
        }
    }

    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Part of `AM_SetState`.  There is no limit for scripts.
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    /// `ChangeWindowScale`
    pub fn change_scale(&mut self, factor: f32) {
        self.scale = (self.scale * factor).max(1.0).min(MAX_SCALE);
    }

    /// Moves by this distance in each tic, until it is set to 0.
    pub fn set_panning(&mut self, panning: Point) {
        self.panning = panning;
    }

    /// Zooms by this factor in each tic, until it is set to `None`.
    pub fn set_zooming(&mut self, zooming: Option<f32>) {
        self.zooming = zooming;
    }

    /// Updates on game tick (`AM_Ticker`)
    pub fn tick(&mut self, bounds: &Bounds) {
        if !self.active {
            return;
        }
        // Change x,y location
        if !self.options.follow {
            // limit position, don't go outside of the map
            let x = self.centre.x + self.panning.x;
            let y = self.centre.y + self.panning.y;
            self.centre.x = x.min(bounds.right).max(bounds.left);
            self.centre.y = y.min(bounds.top).max(bounds.bottom);
        }
        // Change the zoom if necessary
        if let Some(factor) = self.zooming {
            self.change_scale(factor);
        }
    }

    /// adds a marker at the current location (`AddMark`)
    ///
    /// The tenth one replaces the first one.  The result is the position of the mark,
    /// from 0.
    pub fn add_mark(&mut self) -> usize {
        let mark = self.next_mark;
        self.marks[mark] = Some(self.centre);
        self.next_mark = (mark + 1) % MARK_COUNT;
        mark
    }

    pub fn clear_marks(&mut self) {
        self.marks = [None; MARK_COUNT];
        self.next_mark = 0;
    }

    /// The marks to show, with their positions.
    ///
    /// Number 28 in `docs/observed-bugs.md`: a mark can be at the place which C++ uses
    /// for no mark.
    pub fn marks(&self) -> impl Iterator<Item = (usize, Point)> {
        let marks = self.marks.iter().enumerate();
        marks.filter_map(|(i, mark)| mark.filter(|mark| mark.x != NO_MARK_X).map(|mark| (i, mark)))
    }

    /// The player has entered the cheat for the automap (part of `AM_Responder`).
    pub fn cheat(&mut self) {
        self.cheat = (self.cheat + 1) % 3;
        self.options.things = self.cheat == 2;
        self.options.walls = self.cheat >= 1;
    }

    /// The player is then drawn with another arrow.
    pub fn is_cheating(&self) -> bool {
        self.cheat > 0
    }
}
