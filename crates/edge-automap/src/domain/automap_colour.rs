use edge_core::domain::Colour;

/// What a line on the automap stands for (`automap_color_e`).
//
// NOTE: these numbers here must match the COAL API script
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AutomapColour {
    Grid,

    Allmap,
    Wall,
    Step,
    Ledge,
    Ceiling,
    Secret,

    Player,
    Monster,
    Corpse,
    Item,
    Missile,
    Scenery,
}

/// Automap colors (`am_colors`)
///
/// The scripts of the status bar can change them.
#[derive(Clone, Debug, PartialEq)]
pub struct AutomapColourStore([Colour; 13]);

impl AutomapColourStore {
    pub fn get(&self, colour: AutomapColour) -> Colour {
        self.0[colour as usize]
    }

    /// `AM_SetColor`
    pub fn set(&mut self, colour: AutomapColour, value: Colour) {
        self.0[colour as usize] = value;
    }
}

impl Default for AutomapColourStore {
    // NOTE: this order must match the one in the COAL API script
    fn default() -> AutomapColourStore {
        AutomapColourStore([
            Colour::new(40, 40, 112),   // Grid
            Colour::new(112, 112, 112), // Allmap
            Colour::new(255, 0, 0),     // Wall
            Colour::new(192, 128, 80),  // Step
            Colour::new(192, 128, 80),  // Ledge
            Colour::new(220, 220, 0),   // Ceiling
            Colour::new(0, 200, 200),   // Secret
            Colour::new(255, 255, 255), // Player
            Colour::new(0, 255, 0),     // Monster
            Colour::new(220, 0, 0),     // Corpse
            Colour::new(0, 0, 255),     // Item
            Colour::new(255, 188, 0),   // Missile
            Colour::new(120, 60, 30),   // Scenery
        ])
    }
}
