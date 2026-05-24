use crate::{
    START_INSTANT,
    cfg::CFG,
    ser::{Deserialise, Serialise},
};
use core::{
    fmt::{self, Display, Formatter},
    ops::{Not, Sub},
};
use serde::Deserialize;
use std::time::Instant;
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Body {
    Bishop,
    King,
    Knight,
    Pawn,
    Queen,
    Rook,
}
impl Body {
    pub fn from_sym(char: char) -> Option<Self> {
        match char {
            'B' | '♗' | '♝' => Some(Self::Bishop),
            'K' | '♔' | '♚' => Some(Self::King),
            'N' | '♘' | '♞' => Some(Self::Knight),
            'Q' | '♕' | '♛' => Some(Self::Queen),
            'R' | '♖' | '♜' => Some(Self::Rook),
            '♙' | '♟' => Some(Self::Pawn),
            _ => None,
        }
    }
    pub fn sym(self, tribe: Tribe) -> char {
        CFG.get_or_init(Default::default).sym_enc().get(tribe, self)
    }
}
impl Deserialise for Body {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((Self::Bishop, 1)),
            1 => Ok((Self::King, 1)),
            2 => Ok((Self::Knight, 1)),
            3 => Ok((Self::Pawn, 1)),
            4 => Ok((Self::Queen, 1)),
            5 => Ok((Self::Rook, 1)),
            _ => Err("bad body"),
        }
    }
}
impl Deserialise for Loc {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        Ok((
            Self {
                file: (bytes.first().ok_or("no byte for\x1b[34m file\x1b[39m")? + b'a') as _,
                rank: bytes.get(1).ok_or("no byte for\x1b[34m rank\x1b[39m")? + 1,
            },
            2,
        ))
    }
}
impl Deserialise for Man {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        let (body, mut index) =
            Deserialise::from_bytes(bytes).map_err(|err| format!["\x1b[34mbody\x1b[39m: {err}"])?;
        let (loc, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mloc\x1b[39m: {err}"])?;
        index += delta_index;
        let (tribe, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mtribe\x1b[39m: {err}"])?;
        Ok((Self { body, loc, tribe }, index + delta_index))
    }
}
impl Deserialise for Tribe {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((Self::Chaos, 1)),
            1 => Ok((Self::Order, 1)),
            _ => Err("bad byte"),
        }
    }
}
impl Display for Body {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write![f, "{}", self.sym(Tribe::Order)]
    }
}
impl Display for Loc {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write![f, "{}{}", self.file, self.rank]
    }
}
impl Display for Man {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write![f, "{}{}", self.sym(), self.loc]
    }
}
impl Display for Tribe {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Chaos => write![f, "chaos"],
            Self::Order => write![f, "order"],
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loc {
    file: char,
    rank: u8,
}
impl Loc {
    pub fn file(self) -> char {
        self.file
    }
    pub fn new(file: char, rank: u8) -> Result<Self, &'static str> {
        if !matches![file, 'a'..='h'] {
            return Err("bad character for file");
        }
        if !matches![rank, 1..=8] {
            return Err("bad number for rank");
        }
        Ok(Self { file, rank })
    }
    pub fn rank(self) -> u8 {
        self.rank
    }
    pub fn with_shift(self, file_dif: i8, rank_dif: i8) -> Result<Self, &'static str> {
        let file @ 'a'..='h' = (self.file as i8 + file_dif) as u8 as _ else {
            return Err("file with shift out of bounds");
        };
        let rank @ 1..=8 = (self.rank as i8 + rank_dif) as _ else {
            return Err("rank with shift out of bounds");
        };
        Ok(Self { file, rank })
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Man {
    pub body: Body,
    pub loc: Loc,
    pub tribe: Tribe,
}
impl Man {
    pub fn sym(&self) -> char {
        self.body.sym(self.tribe)
    }
}
impl Not for Tribe {
    type Output = Self;
    fn not(self) -> Self::Output {
        if self == Self::Chaos {
            Self::Order
        } else {
            Self::Chaos
        }
    }
}
impl Serialise for Body {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Bishop => vec![0],
            Self::King => vec![1],
            Self::Knight => vec![2],
            Self::Pawn => vec![3],
            Self::Queen => vec![4],
            Self::Rook => vec![5],
        }
    }
}
impl Serialise for Loc {
    fn to_bytes(&self) -> Vec<u8> {
        vec![self.file as u8 - b'a', self.rank - 1]
    }
}
impl Serialise for Man {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4);
        bytes.extend(self.body.to_bytes());
        bytes.extend(self.loc.to_bytes());
        bytes.extend(self.tribe.to_bytes());
        bytes
    }
}
impl Serialise for Tribe {
    fn to_bytes(&self) -> Vec<u8> {
        if *self == Self::Chaos {
            vec![0]
        } else {
            vec![1]
        }
    }
}
impl Sub for Loc {
    type Output = (i8, i8);
    fn sub(self, rhs: Self) -> (i8, i8) {
        (
            self.file as i8 - rhs.file as i8,
            self.rank as i8 - rhs.rank as i8,
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tribe {
    Chaos,
    Order,
}
impl Tribe {
    pub fn random() -> Self {
        if START_INSTANT
            .get()
            .unwrap_or(&Instant::now())
            .elapsed()
            .subsec_nanos()
            & 1
            == 0
        {
            Self::Chaos
        } else {
            Self::Order
        }
    }
}
impl TryFrom<&str> for Tribe {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty string".into());
        }
        if value == Self::Chaos.to_string() {
            Ok(Self::Chaos)
        } else if value == Self::Order.to_string() {
            Ok(Self::Order)
        } else {
            Err(format![
                "bad string, do write \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\"",
                Self::Chaos,
                Self::Order,
            ])
        }
    }
}
