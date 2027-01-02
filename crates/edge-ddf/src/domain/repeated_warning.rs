/// A warning which a mod can cause many times.  It is logged each time, with
/// its own target.  The code which shows the messages can use this to stop
/// after a few of them.
pub struct RepeatedWarning {
    /// The `target` of the log message.
    pub target: &'static str,
    /// Shown once instead of the rest.
    pub summary: &'static str,
}

impl RepeatedWarning {
    pub const ALL: [RepeatedWarning; 1] = [RepeatedWarning::LARGE_LIGHT];

    pub const LARGE_LIGHT: RepeatedWarning = RepeatedWarning {
        target: "edge_ddf::large_light",
        summary: "More too large DLIGHT_RADIUS values found....",
    };
}
