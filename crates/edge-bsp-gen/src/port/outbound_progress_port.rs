/// Shows the user how far the work is.
pub trait OutboundProgressPort {
    /// What is being done now (`E_NodeMessage`).
    fn message(&self, text: &str);

    /// How much of the WAD is ready, in percent (`E_NodeProgress`).
    fn progress(&self, percent: i32);
}
