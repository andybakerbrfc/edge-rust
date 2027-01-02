use std::fmt::{Display, Write as _};
use std::io::{self, BufRead, Write};
use std::str::{FromStr, SplitWhitespace};

use crate::domain::{Demo, DemoHeader, DemoPlayer, DemoTic, GameOption, PlayerKind, TicCommand};
use crate::port::{InboundDemoPort, OutboundDemoPort};

const FIRST_LINE: &str = "edge-demo 1";

/// A demo as text, with one line for each tic:
///
/// ```text
/// edge-demo 1
/// engine 1.35.0
/// file DOOM.WAD
/// level E1M1
/// skill 4
/// deathmatch 0
/// seed 12345
/// player 0 human
/// player 1 bot
/// option nomonsters 0
/// tics
/// 1 17 0123456789abcdef | 0 50 0 0 -640 0 1 0 | 1 0 0 0 0 0 0 0
/// end level-exited
/// ```
///
/// A tic has its number, which starts at 1, the state of the random numbers for effects
/// before it, and the checksum after it.  This is followed by the command of each player:
/// number of the player, forward, side, upward, turn, look, buttons and extended buttons.
///
/// The last line is missing if the recording stopped before the level was exited.
pub struct TextDemoAdapter<F> {
    file: F,
    tics: usize,
}

impl<F> TextDemoAdapter<F> {
    pub fn new(file: F) -> Self {
        Self { file, tics: 0 }
    }
}

/// Text from outside must not start another line.
fn one_line(text: &str) -> String {
    text.replace(|c: char| c.is_control(), "?")
}

impl<F: Write> OutboundDemoPort for TextDemoAdapter<F> {
    fn write_header(&mut self, header: &DemoHeader) -> io::Result<()> {
        let mut text = format!("{FIRST_LINE}\n");
        let mut line = |name: &str, value: &dyn Display| {
            // writing to a String cannot fail
            let _ = writeln!(text, "{name} {value}");
        };
        line("engine", &one_line(&header.engine));
        for file in &header.files {
            line("file", &one_line(file));
        }
        line("level", &one_line(&header.level));
        line("skill", &header.skill);
        line("deathmatch", &header.deathmatch);
        line("seed", &header.seed);
        for player in &header.players {
            let kind = match player.kind {
                PlayerKind::Human => "human",
                PlayerKind::Bot => "bot",
            };
            line("player", &format_args!("{} {kind}", player.number));
        }
        for option in &header.options {
            line("option", &format_args!("{} {}", option.name, option.value));
        }
        text.push_str("tics\n");
        self.file.write_all(text.as_bytes())?;
        self.file.flush()
    }

    fn write_tic(&mut self, tic: &DemoTic) -> io::Result<()> {
        self.tics += 1;
        let mut line = format!("{} {} {:016x}", self.tics, tic.effects_random, tic.state_hash);
        for c in &tic.commands {
            let _ = write!(
                line,
                " | {} {} {} {} {} {} {} {}",
                c.player, c.forward, c.side, c.upward, c.turn, c.look, c.buttons,
                c.extended_buttons
            );
        }
        line.push('\n');
        self.file.write_all(line.as_bytes())?;
        self.file.flush()
    }

    fn write_level_exit(&mut self) -> io::Result<()> {
        self.file.write_all(b"end level-exited\n")?;
        self.file.flush()
    }
}

impl<F: BufRead> InboundDemoPort for TextDemoAdapter<F> {
    fn read(&mut self) -> io::Result<Demo> {
        let mut text = String::new();
        self.file.read_to_string(&mut text)?;
        let mut lines = text.lines().zip(1..);

        if lines.next().map(|(line, _)| line) != Some(FIRST_LINE) {
            return Err(invalid(1, &format!("expected '{FIRST_LINE}'")));
        }
        let mut demo = Demo {
            header: read_header(&mut lines)?,
            tics: Vec::new(),
            level_exited: false,
        };
        for (line, number) in lines {
            if demo.level_exited {
                return Err(invalid(number, "text after the end"));
            }
            if line == "end level-exited" {
                demo.level_exited = true;
                continue;
            }
            let tic = read_tic(line, demo.tics.len() + 1).map_err(|e| invalid(number, &e))?;
            demo.tics.push(tic);
        }
        Ok(demo)
    }
}

fn invalid(line: usize, message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("line {line}: {message}"))
}

/// Reads up to the line `tics`.
fn read_header<'a>(lines: &mut impl Iterator<Item = (&'a str, usize)>) -> io::Result<DemoHeader> {
    let (mut engine, mut level) = (None, None);
    let (mut skill, mut deathmatch, mut seed) = (None, None, None);
    let (mut files, mut players, mut options) = (Vec::new(), Vec::new(), Vec::new());
    let mut last = 1;

    for (line, number) in lines {
        last = number;
        if line == "tics" {
            let missing = |name| move || invalid(number, &format!("the header has no {name}"));
            return Ok(DemoHeader {
                engine: engine.ok_or_else(missing("engine"))?,
                files,
                level: level.ok_or_else(missing("level"))?,
                skill: skill.ok_or_else(missing("skill"))?,
                deathmatch: deathmatch.ok_or_else(missing("deathmatch"))?,
                seed: seed.ok_or_else(missing("seed"))?,
                players,
                options,
            });
        }
        let (name, value) = line.split_once(' ').unwrap_or((line, ""));
        let mut words = value.split_whitespace();
        let result = match name {
            "engine" => Ok(engine = Some(value.to_owned())),
            "file" => Ok(files.push(value.to_owned())),
            "level" => Ok(level = Some(value.to_owned())),
            "skill" => last_word(&mut words).map(|v| skill = Some(v)),
            "deathmatch" => last_word(&mut words).map(|v| deathmatch = Some(v)),
            "seed" => last_word(&mut words).map(|v| seed = Some(v)),
            "player" => read_player(&mut words).map(|v| players.push(v)),
            "option" => read_option(&mut words).map(|v| options.push(v)),
            _ => Err(format!("unknown entry '{name}'")),
        };
        result.map_err(|e| invalid(number, &e))?;
    }
    Err(invalid(last, "the header is incomplete"))
}

fn word<T: FromStr>(words: &mut SplitWhitespace) -> Result<T, String> {
    let word = words.next().ok_or("a value is missing")?;
    word.parse().map_err(|_| format!("wrong value '{word}'"))
}

fn end(words: &mut SplitWhitespace) -> Result<(), String> {
    words.next().map_or(Ok(()), |word| Err(format!("unexpected '{word}'")))
}

fn last_word<T: FromStr>(words: &mut SplitWhitespace) -> Result<T, String> {
    let value = word(words)?;
    end(words)?;
    Ok(value)
}

fn read_player(words: &mut SplitWhitespace) -> Result<DemoPlayer, String> {
    let number = word(words)?;
    let kind = match last_word::<String>(words)?.as_str() {
        "human" => PlayerKind::Human,
        "bot" => PlayerKind::Bot,
        other => return Err(format!("unknown kind of player '{other}'")),
    };
    Ok(DemoPlayer { number, kind })
}

fn read_option(words: &mut SplitWhitespace) -> Result<GameOption, String> {
    Ok(GameOption {
        name: word(words)?,
        value: last_word(words)?,
    })
}

fn read_tic(line: &str, expected_number: usize) -> Result<DemoTic, String> {
    let mut parts = line.split('|');
    let mut words = parts.next().unwrap_or_default().split_whitespace();
    let number: usize = word(&mut words)?;
    if number != expected_number {
        return Err(format!("expected tic {expected_number}, not {number}"));
    }
    let effects_random = word(&mut words)?;
    let hash: String = last_word(&mut words)?;
    let state_hash =
        u64::from_str_radix(&hash, 16).map_err(|_| format!("wrong checksum '{hash}'"))?;

    let commands = parts.map(|part| {
        let mut words = part.split_whitespace();
        Ok(TicCommand {
            player: word(&mut words)?,
            forward: word(&mut words)?,
            side: word(&mut words)?,
            upward: word(&mut words)?,
            turn: word(&mut words)?,
            look: word(&mut words)?,
            buttons: word(&mut words)?,
            extended_buttons: last_word(&mut words)?,
        })
    });
    Ok(DemoTic {
        effects_random,
        commands: commands.collect::<Result<_, String>>()?,
        state_hash,
    })
}
