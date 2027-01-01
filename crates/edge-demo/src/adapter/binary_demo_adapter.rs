use std::io::{self, BufRead, Write};

use crate::domain::{
    Demo, DemoFormat, DemoHeader, DemoPlayer, DemoTic, GameOption, PlayerKind, TicCommand,
};
use crate::port::{InboundDemoPort, OutboundDemoPort};

const MAGIC: [u8; 8] = DemoFormat::BINARY_START;
const VERSION: u16 = 1;

const TIC: u8 = 1;
const LEVEL_EXITED: u8 = 2;

/// A demo as binary data.  All numbers are little-endian:
///
/// ```text
/// demo:    "EDGEDEMO", u16 version (1), header, records until the end of the file
/// header:  text engine, list of text files, text level, i32 skill, i32 deathmatch, i32 seed,
///          list of players (u8 number, u8 kind: 0 human, 1 bot),
///          list of options (text name, i32 value)
/// record:  u8 1, u8 state of the random numbers for effects, u64 checksum,
///          u8 number of commands, commands
///     or:  u8 2, the level was exited (the last record)
/// command: u8 player, i8 forward, i8 side, i8 upward, i16 turn, i16 look,
///          u8 buttons, u8 extended buttons
/// text:    u16 length, UTF-8
/// list:    u16 length, entries
/// ```
///
/// The values have the same meaning as in the text format
/// ([`TextDemoAdapter`](super::TextDemoAdapter)).
pub struct BinaryDemoAdapter<F> {
    file: F,
}

impl<F> BinaryDemoAdapter<F> {
    pub fn new(file: F) -> Self {
        Self { file }
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

fn put_length(data: &mut Vec<u8>, length: usize) -> io::Result<()> {
    let length = u16::try_from(length)
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too much data for a demo"))?;
    data.extend(length.to_le_bytes());
    Ok(())
}

fn put_text(data: &mut Vec<u8>, text: &str) -> io::Result<()> {
    put_length(data, text.len())?;
    data.extend(text.as_bytes());
    Ok(())
}

impl<F: Write> BinaryDemoAdapter<F> {
    fn write(&mut self, data: &[u8]) -> io::Result<()> {
        self.file.write_all(data)?;
        self.file.flush()
    }
}

impl<F: Write> OutboundDemoPort for BinaryDemoAdapter<F> {
    fn write_header(&mut self, header: &DemoHeader) -> io::Result<()> {
        let mut data = MAGIC.to_vec();
        data.extend(VERSION.to_le_bytes());
        put_text(&mut data, &header.engine)?;
        put_length(&mut data, header.files.len())?;
        for file in &header.files {
            put_text(&mut data, file)?;
        }
        put_text(&mut data, &header.level)?;
        for value in [header.skill, header.deathmatch, header.seed] {
            data.extend(value.to_le_bytes());
        }
        put_length(&mut data, header.players.len())?;
        for player in &header.players {
            let kind = match player.kind {
                PlayerKind::Human => 0,
                PlayerKind::Bot => 1,
            };
            data.extend([player.number, kind]);
        }
        put_length(&mut data, header.options.len())?;
        for option in &header.options {
            put_text(&mut data, &option.name)?;
            data.extend(option.value.to_le_bytes());
        }
        self.write(&data)
    }

    fn write_tic(&mut self, tic: &DemoTic) -> io::Result<()> {
        let count = u8::try_from(tic.commands.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "too many players"))?;
        let mut data = vec![TIC, tic.effects_random];
        data.extend(tic.state_hash.to_le_bytes());
        data.push(count);
        for c in &tic.commands {
            data.push(c.player);
            data.extend([c.forward, c.side, c.upward].map(|v| v as u8));
            data.extend(c.turn.to_le_bytes());
            data.extend(c.look.to_le_bytes());
            data.extend([c.buttons, c.extended_buttons]);
        }
        self.write(&data)
    }

    fn write_level_exit(&mut self) -> io::Result<()> {
        self.write(&[LEVEL_EXITED])
    }
}

impl<F: BufRead> InboundDemoPort for BinaryDemoAdapter<F> {
    fn read(&mut self) -> io::Result<Demo> {
        if self.take().ok() != Some(MAGIC) {
            return Err(invalid("this is not a demo in the binary format"));
        }
        let version = self.u16()?;
        if version != VERSION {
            return Err(invalid(&format!("unknown version {version} of the format")));
        }
        let mut demo = Demo {
            header: self.header()?,
            tics: Vec::new(),
            level_exited: false,
        };
        while !self.file.fill_buf()?.is_empty() {
            if demo.level_exited {
                return Err(invalid("data after the end"));
            }
            match self.u8()? {
                TIC => demo.tics.push(self.tic()?),
                LEVEL_EXITED => demo.level_exited = true,
                other => return Err(invalid(&format!("unknown record {other}"))),
            }
        }
        Ok(demo)
    }
}

impl<F: BufRead> BinaryDemoAdapter<F> {
    fn take<const N: usize>(&mut self) -> io::Result<[u8; N]> {
        let mut data = [0; N];
        self.file.read_exact(&mut data)?;
        Ok(data)
    }

    fn u8(&mut self) -> io::Result<u8> {
        self.take().map(u8::from_le_bytes)
    }

    fn i8(&mut self) -> io::Result<i8> {
        self.take().map(i8::from_le_bytes)
    }

    fn u16(&mut self) -> io::Result<u16> {
        self.take().map(u16::from_le_bytes)
    }

    fn i16(&mut self) -> io::Result<i16> {
        self.take().map(i16::from_le_bytes)
    }

    fn i32(&mut self) -> io::Result<i32> {
        self.take().map(i32::from_le_bytes)
    }

    fn text(&mut self) -> io::Result<String> {
        let mut data = vec![0; self.u16()?.into()];
        self.file.read_exact(&mut data)?;
        String::from_utf8(data).map_err(|_| invalid("a text is not UTF-8"))
    }

    fn list<T>(&mut self, entry: impl Fn(&mut Self) -> io::Result<T>) -> io::Result<Vec<T>> {
        let length = self.u16()?;
        (0..length).map(|_| entry(self)).collect()
    }

    // The fields are in the order of the file: Rust evaluates them in the order in which
    // they are written.
    fn header(&mut self) -> io::Result<DemoHeader> {
        Ok(DemoHeader {
            engine: self.text()?,
            files: self.list(Self::text)?,
            level: self.text()?,
            skill: self.i32()?,
            deathmatch: self.i32()?,
            seed: self.i32()?,
            players: self.list(Self::player)?,
            options: self.list(|demo| {
                Ok(GameOption {
                    name: demo.text()?,
                    value: demo.i32()?,
                })
            })?,
        })
    }

    fn player(&mut self) -> io::Result<DemoPlayer> {
        Ok(DemoPlayer {
            number: self.u8()?,
            kind: match self.u8()? {
                0 => PlayerKind::Human,
                1 => PlayerKind::Bot,
                other => return Err(invalid(&format!("unknown kind of player {other}"))),
            },
        })
    }

    fn tic(&mut self) -> io::Result<DemoTic> {
        let effects_random = self.u8()?;
        let state_hash = u64::from_le_bytes(self.take()?);
        let count = self.u8()?;
        let commands = (0..count).map(|_| self.command()).collect::<io::Result<_>>()?;
        Ok(DemoTic {
            effects_random,
            commands,
            state_hash,
        })
    }

    fn command(&mut self) -> io::Result<TicCommand> {
        Ok(TicCommand {
            player: self.u8()?,
            forward: self.i8()?,
            side: self.i8()?,
            upward: self.i8()?,
            turn: self.i16()?,
            look: self.i16()?,
            buttons: self.u8()?,
            extended_buttons: self.u8()?,
        })
    }
}
