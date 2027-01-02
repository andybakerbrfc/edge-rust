/// What one player does in one tic (`ticcmd_t`, without the fields for networking and chat).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TicCommand {
    /// Number of the player, starting at 0.
    pub player: u8,
    pub forward: i8,
    pub side: i8,
    pub upward: i8,
    /// Horizontal turning, in 1/65536 of a full turn.
    pub turn: i16,
    /// Looking up and down, in the same unit.
    pub look: i16,
    /// The `BT_` values of `cpp/src/e_ticcmd.h`.
    pub buttons: u8,
    /// The `EBT_` values of the same file.
    pub extended_buttons: u8,
}
