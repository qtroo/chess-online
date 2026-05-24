use crate::{
    game::Game,
    man::Tribe,
    ser::{Deserialise, Serialise},
};
use core::{
    fmt::{self, Display, Formatter, Write},
    time::Duration,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Add,
    Clocks,
    Default,
    Evolve,
    Export,
    Import,
    Rm,
    Start,
    TribeToggle,
}
impl Default for Play {
    fn default() -> Self {
        Self {
            game: Default::default(),
            clocks: (Duration::from_secs(600), Duration::from_secs(600)),
            is_muted: false,
            tribe: Tribe::random(),
        }
    }
}
impl Deserialise for Play {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        let (your_clock, mut index) = Deserialise::from_bytes(bytes)
            .map_err(|err| format!["\x1b[34mclocks.0\x1b[39m: {err}"])?;
        let (foe_clock, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mclocks.1\x1b[39m: {err}"])?;
        index += delta_index;
        let (game, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mgame\x1b[39m: {err}"])?;
        index += delta_index;
        let (is_muted, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mis_muted\x1b[39m: {err}"])?;
        index += delta_index;
        let (tribe, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mtribe\x1b[39m: {err}"])?;
        Ok((
            Self {
                clocks: (your_clock, foe_clock),
                game,
                is_muted,
                tribe,
            },
            index + delta_index,
        ))
    }
}
impl Display for Cmd {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Add => write![f, "add"],
            Self::Clocks => write![f, "clocks"],
            Self::Default => write![f, "default"],
            Self::Evolve => write![f, "evolve"],
            Self::Export => write![f, "export"],
            Self::Import => write![f, "import"],
            Self::Rm => write![f, "rm"],
            Self::Start => write![f, "start"],
            Self::TribeToggle => write![f, "tribe toggle"],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Play {
    pub clocks: (Duration, Duration),
    pub game: Game,
    pub is_muted: bool,
    pub tribe: Tribe,
}
impl Play {
    pub fn foe_clock_write(&self, writer: &mut impl Write) {
        clock_write(writer, self.clocks.1);
    }
    pub fn game_write(&self, writer: &mut impl Write) {
        self.game.write(writer, self.tribe);
    }
    pub fn your_clock_write(&self, writer: &mut impl Write) {
        clock_write(writer, self.clocks.0);
    }
}
impl Serialise for Play {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4096);
        bytes.extend(self.clocks.0.to_bytes());
        bytes.extend(self.clocks.1.to_bytes());
        bytes.extend(self.game.to_bytes());
        bytes.extend(self.is_muted.to_bytes());
        bytes.extend(self.tribe.to_bytes());
        bytes
    }
}
impl TryFrom<&str> for Cmd {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty string".into());
        }
        if value == Self::Add.to_string() {
            Ok(Self::Add)
        } else if value == Self::Clocks.to_string() {
            Ok(Self::Clocks)
        } else if value == Self::Default.to_string() {
            Ok(Self::Default)
        } else if value == Self::Evolve.to_string() {
            Ok(Self::Evolve)
        } else if value == Self::Export.to_string() {
            Ok(Self::Export)
        } else if value == Self::Import.to_string() {
            Ok(Self::Import)
        } else if value == Self::Rm.to_string() {
            Ok(Self::Rm)
        } else if value == Self::Start.to_string() {
            Ok(Self::Start)
        } else if value == Self::TribeToggle.to_string() {
            Ok(Self::TribeToggle)
        } else {
            Err(format![
                "bad string, do write \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\"",
                Self::Add,
                Self::Clocks,
                Self::Default,
                Self::Evolve,
                Self::Export,
                Self::Import,
                Self::Rm,
                Self::Start,
                Self::TribeToggle,
            ])
        }
    }
}
pub fn clock_write(writer: &mut impl Write, clock: Duration) {
    let secs = clock.as_secs();
    if secs == 0 {
        _ = write![writer, "00:00:{}", clock.subsec_millis() / 100];
    } else {
        let mins = secs / 60;
        let hours = mins / 60;
        if hours == 0 {
            _ = write![writer, "{:02}:{:02}", mins % 60, secs % 60];
        } else {
            _ = write![writer, "{}:{:02}:{:02}", hours, mins % 60, secs % 60];
        }
    }
}
