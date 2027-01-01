use edge_core::domain::{PlayerId, SoundRole};

/// Sound Categories (`sound_category_e`)
///
/// Each category has a minimum number of channels (say N).
/// Sounds of a category are GUARANTEED to play when there
/// are less than N sounds of that category already playing.
///
/// So while more than N sounds of a category can be active at
/// a time, the extra ones are "hogging" channels belonging to
/// other categories, and will be kicked out (trumped) if there
/// are no other free channels.
///
/// The order here is significant, if the channel limit for a
/// category is set to zero, then NEXT category is tried.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SoundCategory {
    /// for the user interface (menus, tips)
    Interface,
    /// for console player (pain, death, pickup)
    Player,
    /// for console player's weapon
    Weapon,
    /// for all other players (DM or COOP)
    Opponent,
    /// for all monster sounds
    Monster,
    /// for all objects (esp. projectiles)
    Object,
    /// for doors, lifts and map scripts
    Level,
}

impl SoundCategory {
    /// `displayed` is the player whose view is on the screen (`displayplayer`).
    /// This is the second half of `P_MobjGetSfxCategory` and `WeapSfxCat`.
    ///
    /// For weapons, pickups, jumps and the jetpack, C++ uses `consoleplayer`
    /// instead.  This differs only while watching another player.
    pub fn of(role: SoundRole, displayed: PlayerId) -> SoundCategory {
        match role {
            SoundRole::Interface => SoundCategory::Interface,
            SoundRole::Player(player) if player == displayed => SoundCategory::Player,
            SoundRole::Weapon(player) if player == displayed => SoundCategory::Weapon,
            SoundRole::Player(_) | SoundRole::Weapon(_) => SoundCategory::Opponent,
            SoundRole::Monster => SoundCategory::Monster,
            SoundRole::Object => SoundCategory::Object,
            SoundRole::Level => SoundCategory::Level,
        }
    }

    /// The volume depends on the distance and the direction.
    pub fn is_positional(self) -> bool {
        self >= SoundCategory::Opponent
    }
}
