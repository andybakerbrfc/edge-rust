/// Everything needed to start the same game again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoHeader {
    /// Version of EDGE which recorded the demo.
    pub engine: String,
    /// Names of the WADs and other data files, without their folders, in the order in
    /// which they were loaded.
    pub files: Vec<String>,
    /// Name of the level, such as `E1M1`.
    pub level: String,
    /// As for the option `-skill`: 1 is the easiest.
    pub skill: i32,
    /// 0 for none, 1 for normal, 2 for the alternative rules.
    pub deathmatch: i32,
    /// As for the option `-seed`.
    pub seed: i32,
    pub players: Vec<DemoPlayer>,
    /// The options in effect on this level, after the level has changed them.
    pub options: Vec<GameOption>,
}

impl DemoHeader {
    /// What is not the same in the game which is being played, as text for messages.  The
    /// version of EDGE does not count: comparing versions is what demos are for.
    pub fn differences(&self, game: &DemoHeader) -> Vec<String> {
        let mut result = Vec::new();
        let mut compare = |name: &str, demo: String, game: String| {
            if demo != game {
                result.push(format!("{name}: {demo} in the demo, {game} in the game"));
            }
        };
        compare("files", self.files.join(", "), game.files.join(", "));
        compare("level", self.level.clone(), game.level.clone());
        compare("skill", self.skill.to_string(), game.skill.to_string());
        compare("deathmatch", self.deathmatch.to_string(), game.deathmatch.to_string());
        compare("seed", self.seed.to_string(), game.seed.to_string());
        compare("players", format!("{:?}", self.players), format!("{:?}", game.players));
        for option in &self.options {
            let other = game.options.iter().find(|other| other.name == option.name);
            let other = other.map_or("none".to_owned(), |other| other.value.to_string());
            compare(&option.name, option.value.to_string(), other);
        }
        result
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DemoPlayer {
    /// Starts at 0.
    pub number: u8,
    pub kind: PlayerKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerKind {
    Human,
    Bot,
}

/// A setting which can change how the game goes on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameOption {
    /// A single word.
    pub name: String,
    /// 0 and 1 for off and on.
    pub value: i32,
}
