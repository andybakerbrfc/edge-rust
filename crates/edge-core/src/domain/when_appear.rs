use crate::domain::flag_set::flag_set;

flag_set! {
    /// The skill levels and kinds of games in which something exists
    /// (`when_appear_e`).
    ///
    /// -AJA- 1999/10/24: Reimplemented when_appear_e type.
    WhenAppear {
        SKILL_LEVEL_1 = 0x0001;
        SKILL_LEVEL_2 = 0x0002;
        SKILL_LEVEL_3 = 0x0004;
        SKILL_LEVEL_4 = 0x0008;
        SKILL_LEVEL_5 = 0x0010;
        SINGLE = 0x0100;
        COOP = 0x0200;
        DEATH_MATCH = 0x0400;
        SKILL_BITS = 0x001F;
        NET_BITS = 0x0700;
        /// `DEFAULT_APPEAR`
        ALWAYS = 0xFFFF;
    }
}
