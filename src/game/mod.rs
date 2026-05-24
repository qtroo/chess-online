#[cfg(test)]
mod test;
use crate::{
    man::{Body, Loc, Man, Tribe},
    ser::{Deserialise, Serialise},
};
use core::{
    fmt::{self, Display, Formatter, Write},
    mem::swap,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActorInput {
    Cmd(Cmd),
    Nota(Nota),
}
#[derive(Clone, Debug, PartialEq)]
struct Cache {
    bak: (Vec<Man>, u8),
    men: Vec<Man>,
    state: State,
    turn: Tribe,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cmd {
    Draw,
    MuteToggle,
    Resign,
    Takeback,
}
impl Default for Game {
    fn default() -> Self {
        let men = vec![
            Man {
                body: Body::Bishop,
                loc: Loc::new('c', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Bishop,
                loc: Loc::new('c', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Bishop,
                loc: Loc::new('f', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Bishop,
                loc: Loc::new('f', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::King,
                loc: Loc::new('e', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Knight,
                loc: Loc::new('b', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Knight,
                loc: Loc::new('b', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Knight,
                loc: Loc::new('g', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Knight,
                loc: Loc::new('g', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('a', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('a', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('b', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('b', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('c', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('c', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('d', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('d', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('e', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('e', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('f', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('f', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('g', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('g', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('h', 2).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Pawn,
                loc: Loc::new('h', 7).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Queen,
                loc: Loc::new('d', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Queen,
                loc: Loc::new('d', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('a', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('a', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 1).unwrap(),
                tribe: Tribe::Order,
            },
            Man {
                body: Body::Rook,
                loc: Loc::new('h', 8).unwrap(),
                tribe: Tribe::Chaos,
            },
        ];
        Self {
            cache: Cache {
                bak: (men.clone(), 0),
                men: men.clone(),
                state: State::Neutral,
                turn: Tribe::Order,
            },
            deltas: Vec::new(),
            men0: men,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Delta {
    partner_step: Option<Step>,
    step: Step,
    victim_loc: Option<Loc>,
}
impl Deserialise for Cache {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        let mut bak_men = Vec::with_capacity(64);
        let mut index = 1;
        for _ in 0..*bytes
            .first()
            .ok_or("no byte for\x1b[34m bak.0\x1b[39m length")?
        {
            let (man, delta_index) = Deserialise::from_bytes(&bytes[index..])
                .map_err(|err| format!["\x1b[34mbak.0\x1b[39m element: {err}"])?;
            bak_men.push(man);
            index += delta_index;
        }
        let &bak_depth = bytes
            .get(index)
            .ok_or("no byte for\x1b[34m bak.1\x1b[39m")?;
        index += 2;
        let mut men = Vec::with_capacity(64);
        for _ in 0..*bytes
            .get(index - 1)
            .ok_or("no byte for\x1b[34m men\x1b[39m length")?
        {
            let (man, delta_index) = Deserialise::from_bytes(&bytes[index..])
                .map_err(|err| format!["\x1b[34mmen\x1b[39m element: {err}"])?;
            index += delta_index;
            men.push(man);
        }
        let (state, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mstate\x1b[39m: {err}"])?;
        index += delta_index;
        let (turn, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mturn\x1b[39m: {err}"])?;
        Ok((
            Self {
                bak: (bak_men, bak_depth),
                men,
                state,
                turn,
            },
            index + delta_index,
        ))
    }
}
impl Deserialise for Cmd {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((Self::Draw, 1)),
            1 => Ok((Self::MuteToggle, 1)),
            2 => Ok((Self::Resign, 1)),
            3 => Ok((Self::Takeback, 1)),
            _ => Err("bad byte"),
        }
    }
}
impl Deserialise for Delta {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        let (partner_step, mut index) = Deserialise::from_bytes(bytes)
            .map_err(|err| format!["\x1b[34partner_step\x1b[39m: {err}"])?;
        let (step, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mstep\x1b[39m: {err}"])?;
        index += delta_index;
        let (victim_loc, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mvictim_loc\x1b[39m: {err}"])?;
        Ok((
            Self {
                partner_step,
                step,
                victim_loc,
            },
            index + delta_index,
        ))
    }
}
impl Deserialise for Game {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        let (cache, mut index) = Deserialise::from_bytes(bytes)
            .map_err(|err| format!["\x1b[34mcache\x1b[39m: {err}"])?;
        index += 2;
        let mut deltas = Vec::with_capacity(8192);
        for _ in 0..u16::from_le_bytes(
            bytes
                .get(index - 2..index)
                .ok_or("insufficient bytes for\x1b[34m deltas\x1b[39m length")?
                .try_into()
                .unwrap(),
        ) {
            let (delta, delta_index) = Deserialise::from_bytes(&bytes[index..])
                .map_err(|err| format!["\x1b[34mdeltas\x1b[39m element: {err}"])?;
            deltas.push(delta);
            index += delta_index;
        }
        index += 1;
        let mut men0 = Vec::with_capacity(64);
        for _ in 0..*bytes
            .get(index - 1)
            .ok_or("no byte for\x1b[34m men0\x1b[39m length")?
        {
            let (man, delta_index) = Deserialise::from_bytes(&bytes[index..])
                .map_err(|err| format!["\x1b[34mmen0\x1b[39m element: {err}"])?;
            index += delta_index;
            men0.push(man);
        }
        Ok((
            Self {
                cache,
                deltas,
                men0,
            },
            index,
        ))
    }
}
impl Deserialise for SpectatorInput {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte for variant")? {
            0 => {
                let (cmd, index) = Deserialise::from_bytes(&bytes[1..])
                    .map_err(|err| format!["\x1b[34mCmd\x1b[39m(): {err}"])?;
                Ok((Self::Cmd(cmd), index + 1))
            }
            1 => {
                let (delta, index) = Deserialise::from_bytes(&bytes[1..])
                    .map_err(|err| format!["\x1b[34mDelta\x1b[39m(): {err}"])?;
                Ok((Self::Delta(delta), index + 1))
            }
            _ => Err("bad byte for variant".into()),
        }
    }
}
impl Deserialise for State {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((Self::Check, 1)),
            1 => Ok((Self::Checkmate, 1)),
            2 => Ok((Self::Neutral, 1)),
            3 => Ok((Self::Stalemate, 1)),
            _ => Err("bad byte"),
        }
    }
}
impl Deserialise for Step {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), String> {
        let (dst, mut index) =
            Deserialise::from_bytes(bytes).map_err(|err| format!["\x1b[34mdst\x1b[39m: {err}"])?;
        let (promo, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34mpromo\x1b[39m: {err}"])?;
        index += delta_index;
        let (src, delta_index) = Deserialise::from_bytes(&bytes[index..])
            .map_err(|err| format!["\x1b[34msrc\x1b[39m: {err}"])?;
        Ok((Self { dst, promo, src }, index + delta_index))
    }
}
impl Display for Cmd {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Draw => write![f, "draw"],
            Self::MuteToggle => write![f, "mute toggle"],
            Self::Resign => write![f, "resign"],
            Self::Takeback => write![f, "takeback"],
        }
    }
}
impl Display for State {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Self::Check => write![f, "check"],
            Self::Checkmate => write![f, "checkmate"],
            Self::Neutral => write![f, "neutral"],
            Self::Stalemate => write![f, "stalemate"],
        }
    }
}
impl Display for Step {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        write![f, "{}{}", self.src, self.dst]?;
        if let Some(promo) = self.promo {
            write![f, "={promo}"]?;
        }
        Ok(())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    cache: Cache,
    deltas: Vec<Delta>,
    men0: Vec<Man>,
}
impl Game {
    pub fn add(&mut self, man: &Man) -> Result<(), &'static str> {
        if !self.deltas.is_empty() {
            return Err("evolved");
        }
        if man.body == Body::Pawn
            && (man.loc.rank() == 1 && man.tribe == Tribe::Chaos
                || man.loc.rank() == 8 && man.tribe == Tribe::Order)
        {
            return Err("pawn at end rank");
        }
        if self.men0.iter().any(|iter_man| iter_man.loc == man.loc) {
            return Err("occupied location");
        }
        self.cache.bak.0.push(*man);
        self.cache.men.push(*man);
        self.men0.push(*man);
        Ok(())
    }
    fn advance_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        if matches![step.dst.rank(), 1 | 8] {
            let promo = step.promo.ok_or("no promotion")?;
            if !matches![
                promo,
                Body::Bishop | Body::Knight | Body::Queen | Body::Rook,
            ] {
                return Err(format![
                    "bad promotion, do write =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m",
                    Body::Bishop,
                    Body::Knight,
                    Body::Queen,
                    Body::Rook,
                ]);
            }
        } else if step.promo.is_some() {
            return Err("redundant promotion".into());
        }
        if let Some(index) = self
            .deltas
            .iter()
            .rev()
            .position(|delta| delta.step.dst == step.src)
        {
            let mut err = format![
                "step\x1b[34m {}\x1b[39m on ply\x1b[34m Nº{}",
                self.deltas[self.deltas.len() - index - 1].step,
                (self.deltas.len() - index).div_ceil(2),
            ];
            if self.deltas.len() - index & 1 == 0 {
                _ = write![err, "'"];
            }
            return Err(err + "\x1b[39m");
        }
        let rank_dif = step.dst.rank() as i8 - step.src.rank() as i8;
        for man in &self.cache.men {
            if man.loc == step.dst {
                return Err("occupied destination".into());
            }
            if man.loc == step.src.with_shift(0, rank_dif.signum()).unwrap() {
                return Err("occupied path".into());
            }
        }
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc: None,
        })
    }
    pub fn bak_depth(&self) -> u8 {
        self.cache.bak.1
    }
    fn bishop_step_pseudo_validate(&self, step: &Step) -> Result<Delta, &'static str> {
        let (file_dif, rank_dif) = step.dst - step.src;
        if file_dif == 0 || file_dif.abs() != rank_dif.abs() {
            return Err("bad movement");
        }
        if step.promo.is_some() {
            return Err("redundant promotion");
        }
        let victim_loc = if let Some(man) = (1..=file_dif.abs())
            .map(|dif| {
                step.src
                    .with_shift(file_dif.signum() * dif, rank_dif.signum() * dif)
                    .unwrap()
            })
            .find_map(|loc| self.cache.men.iter().find(|man| man.loc == loc))
        {
            if man.loc != step.dst {
                return Err("occupied path");
            }
            if man.tribe == self.cache.turn {
                return Err("ally at destination");
            }
            Some(man.loc)
        } else {
            None
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    fn castling_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        if let Some(index) = self
            .deltas
            .iter()
            .rev()
            .position(|delta| delta.step.dst == step.src)
        {
            let mut err = format![
                "step\x1b[34m {}\x1b[39m on ply\x1b[34m Nº{}",
                self.deltas[self.deltas.len() - index - 1].step,
                (self.deltas.len() - index).div_ceil(2),
            ];
            if self.deltas.len() - index & 1 == 0 {
                _ = write![err, "'"];
            }
            return Err(err + "\x1b[39m");
        }
        if step.promo.is_some() {
            return Err("redundant promotion".into());
        }
        let step_dif = (step.dst - step.src).0;
        let end_dif = if step_dif > 0 { 'h' } else { 'a' } as i8 - step.src.file() as i8;
        let partner_step = if let Some(man) = (1..=end_dif.abs())
            .map(|dif| step.src.with_shift(step_dif.signum() * dif, 0).unwrap())
            .find_map(|loc| self.cache.men.iter().find(|man| man.loc == loc))
        {
            if man.body != Body::Rook
                || matches![(man.loc.file() as i8 - step.src.file() as i8).abs(), 1 | 2]
                || man.tribe != self.cache.turn
            {
                return Err("occupied path".into());
            }
            if let Some(index) = self.deltas.iter().rev().position(|delta| {
                delta.partner_step.is_some_and(|step| step.dst == man.loc)
                    || delta.step.dst == man.loc
            }) {
                let mut err = format![
                    "step\x1b[34m {}\x1b[39m on ply\x1b[34m Nº{}",
                    self.deltas[self.deltas.len() - index - 1].step,
                    (self.deltas.len() - index).div_ceil(2),
                ];
                if self.deltas.len() - index & 1 == 0 {
                    _ = write![err, "'"];
                }
                return Err(err + "\x1b[39m");
            }
            Some(Step {
                dst: step.src.with_shift(step_dif.signum(), 0).unwrap(),
                promo: None,
                src: man.loc,
            })
        } else {
            return Err("no partner".into());
        };
        Ok(Delta {
            partner_step,
            step: *step,
            victim_loc: None,
        })
    }
    fn chaos_write(&self, writer: &mut impl Write) {
        _ = write![writer, " "];
        for file in ('a'..='h').rev() {
            _ = write![writer, "  {file}"];
        }
        _ = writeln![writer];
        for rank in 1..=8 {
            _ = write![writer, "{rank} "];
            for file in ('a'..='h').rev() {
                self.field_write(writer, Loc::new(file, rank).unwrap());
            }
            _ = writeln![writer, " {rank}"];
        }
        _ = write![writer, " "];
        for file in ('a'..='h').rev() {
            _ = write![writer, "  {file}"];
        }
    }
    pub fn delta_apply(&mut self, delta: &Delta) {
        let mut index = 0;
        let mut is_man_handled = false;
        let mut is_partner_handled = delta.partner_step.is_none();
        let mut is_victim_handled = delta.victim_loc.is_none();
        while index != self.cache.men.len() {
            if let Some(step) = delta.partner_step
                && self.cache.men[index].loc == step.src
            {
                self.cache.men[index].loc = step.dst;
                if is_man_handled && is_victim_handled {
                    break;
                }
                index += 1;
                is_partner_handled = true;
            } else if self.cache.men[index].loc == delta.step.src {
                if let Some(promo) = delta.step.promo {
                    self.cache.men[index].body = promo;
                }
                self.cache.men[index].loc = delta.step.dst;
                if is_partner_handled && is_victim_handled {
                    break;
                }
                index += 1;
                is_man_handled = true;
            } else if let Some(loc) = delta.victim_loc
                && self.cache.men[index].loc == loc
            {
                self.cache.men.swap_remove(index);
                if is_man_handled && is_partner_handled {
                    break;
                }
                is_victim_handled = true;
            } else {
                index += 1;
            }
        }
    }
    pub fn evolve(&mut self, step: &Step) -> Result<Delta, String> {
        if matches![self.cache.state, State::Checkmate | State::Stalemate] {
            return Err("finished".into());
        }
        let delta = self.step_validate(step)?;
        self.via_delta_evolve(&delta);
        Ok(delta)
    }
    fn field_write(&self, writer: &mut impl Write, loc: Loc) {
        if self
            .deltas
            .last()
            .is_some_and(|delta| delta.step.dst == loc || delta.step.src == loc)
        {
            _ = write![writer, "\x1b[43m"];
        } else if loc.file() as u8 - b'a' + loc.rank() & 1 == 1 {
            _ = write![writer, "\x1b[46m"];
        }
        if let Some(man) = self.cache.men.iter().find(|man| man.loc == loc) {
            _ = write![writer, " {} ", man.sym()];
        } else {
            _ = write![writer, "   "];
        }
        _ = write![writer, "\x1b[49m"];
    }
    fn king_noncastling_step_pseudo_validate(&self, step: &Step) -> Result<Delta, &'static str> {
        if step.promo.is_some() {
            return Err("redundant promotion");
        }
        let victim_loc = if let Some(man) = self.cache.men.iter().find(|man| man.loc == step.dst) {
            if man.tribe == self.cache.turn {
                return Err("ally at destination");
            }
            Some(man.loc)
        } else {
            None
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    fn king_step_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        let (file_dif, rank_dif) = step.dst - step.src;
        match (file_dif.abs(), rank_dif.abs()) {
            (0, 0) => Err("bad movement".into()),
            (0 | 1, 0 | 1) => self
                .king_noncastling_step_pseudo_validate(step)
                .map_err(Into::into),
            (2, 0) => self.castling_pseudo_validate(step),
            _ => Err("bad movement".into()),
        }
    }
    fn knight_step_pseudo_validate(&self, step: &Step) -> Result<Delta, &'static str> {
        let (file_dif, rank_dif) = step.dst - step.src;
        if !matches![(file_dif.abs(), rank_dif.abs()), (1, 2) | (2, 1)] {
            return Err("bad movement");
        }
        if step.promo.is_some() {
            return Err("redundant promotion");
        }
        let victim_loc = if let Some(man) = self.cache.men.iter().find(|man| man.loc == step.dst) {
            if man.tribe == self.cache.turn {
                return Err("ally at destination");
            }
            Some(man.loc)
        } else {
            None
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    pub fn last_step_write(&mut self, writer: &mut impl Write) -> Result<(), String> {
        _ = write![writer, "Nº{}", self.deltas.len().div_ceil(2)];
        if self.deltas.len() & 1 == 0 {
            _ = write![writer, "'"];
        }
        _ = write![writer, "  "];
        let &delta = self.deltas.last().ok_or("no step")?;
        if let Some(step) = delta.partner_step {
            if step.dst.file() > step.src.file() {
                _ = write![writer, "0-0-0"];
            } else {
                _ = write![writer, "0-0"];
            }
        } else if let Some(loc) = delta.victim_loc
            && loc != delta.step.dst
        {
            _ = write![writer, "ep"];
        } else {
            if self.cache.bak.1 == 0 {
                return Err("insufficient backup depth".into());
            }
            self.undo(1);
            let body = self
                .cache
                .men
                .iter()
                .find(|man| man.loc == delta.step.src)
                .ok_or("vacant source")?
                .body;
            let nota = 'a: {
                for (index, nota) in [
                    Nota {
                        body,
                        dst: delta.step.dst,
                        promo: delta.step.promo,
                        src: (None, None),
                    },
                    Nota {
                        body,
                        dst: delta.step.dst,
                        promo: delta.step.promo,
                        src: (Some(delta.step.src.file()), None),
                    },
                    Nota {
                        body,
                        dst: delta.step.dst,
                        promo: delta.step.promo,
                        src: (None, Some(delta.step.src.rank())),
                    },
                    Nota {
                        body,
                        dst: delta.step.dst,
                        promo: delta.step.promo,
                        src: (Some(delta.step.src.file()), Some(delta.step.src.rank())),
                    },
                ]
                .into_iter()
                .enumerate()
                {
                    if let Err(err) = self.step_infer(&nota) {
                        if index == 3 {
                            return Err(err);
                        }
                        continue;
                    }
                    break 'a nota;
                }
                unreachable![];
            };
            _ = write![writer, "{}", nota.body.sym(self.cache.turn)];
            if let Some(file) = nota.src.0 {
                _ = write![writer, "{file}"];
            }
            if delta.victim_loc.is_some() {
                _ = write![writer, "x"];
            }
            if let Some(rank) = nota.src.1 {
                _ = write![writer, "{rank}"];
            }
            _ = write![writer, "{}", nota.dst];
            if let Some(promo) = nota.promo {
                _ = write![writer, "={promo}"];
            }
            self.via_delta_evolve(&delta);
        }
        match self.state_compute().unwrap() {
            State::Check => _ = write![writer, "+"],
            State::Checkmate => _ = write![writer, "#"],
            _ => {}
        }
        Ok(())
    }
    fn order_write(&self, writer: &mut impl Write) {
        _ = write![writer, " "];
        for file in 'a'..='h' {
            _ = write![writer, "  {file}"];
        }
        _ = writeln![writer];
        for rank in (1..=8).rev() {
            _ = write![writer, "{rank} "];
            for file in 'a'..='h' {
                self.field_write(writer, Loc::new(file, rank).unwrap());
            }
            _ = writeln![writer, " {rank}"];
        }
        _ = write![writer, " "];
        for file in 'a'..='h' {
            _ = write![writer, "  {file}"];
        }
    }
    fn pawn_diagonal_step_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        if matches![step.dst.rank(), 1 | 8] {
            let promo = step.promo.ok_or("no promotion")?;
            if !matches![
                promo,
                Body::Bishop | Body::Knight | Body::Queen | Body::Rook,
            ] {
                return Err(format![
                    "bad promotion, do write =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m",
                    Body::Bishop,
                    Body::Knight,
                    Body::Queen,
                    Body::Rook,
                ]);
            }
        } else if step.promo.is_some() {
            return Err("redundant promotion".into());
        }
        let victim_loc = if let Some(man) = self.cache.men.iter().find(|man| man.loc == step.dst) {
            if man.tribe == self.cache.turn {
                return Err("ally at destination".into());
            }
            Some(man.loc)
        } else if let Some(delta) = self.deltas.last()
            && delta.step.dst.rank().abs_diff(delta.step.src.rank()) == 2
            && let Some(man) = self
                .cache
                .men
                .iter()
                .find(|man| man.body == Body::Pawn && man.loc == delta.step.dst)
            && step.dst - man.loc == (0, step.dst.rank() as i8 - step.src.rank() as i8)
        {
            Some(man.loc)
        } else {
            return Err("no victim".into());
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    fn pawn_nonadvance_straight_step_validate(&self, step: &Step) -> Result<Delta, String> {
        if matches![step.dst.rank(), 1 | 8] {
            let promo = step.promo.ok_or("no promotion")?;
            if !matches![
                promo,
                Body::Bishop | Body::Knight | Body::Queen | Body::Rook,
            ] {
                return Err(format![
                    "bad promotion, do write =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m | =\x1b[34m{}\x1b[39m",
                    Body::Bishop,
                    Body::Knight,
                    Body::Queen,
                    Body::Rook,
                ]);
            }
        } else if step.promo.is_some() {
            return Err("redundant promotion".into());
        }
        if self.cache.men.iter().any(|man| man.loc == step.dst) {
            return Err("occupied destination".into());
        }
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc: None,
        })
    }
    fn pawn_step_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        let (file_dif, rank_dif) = step.dst - step.src;
        if (rank_dif > 0) ^ (self.cache.turn == Tribe::Order) {
            return Err("bad movement".into());
        }
        match (file_dif.abs(), rank_dif.abs()) {
            (0, 1) => self.pawn_nonadvance_straight_step_validate(step),
            (0, 2) => self.advance_pseudo_validate(step),
            (1, 1) => self.pawn_diagonal_step_pseudo_validate(step),
            _ => Err("bad movement".into()),
        }
    }
    fn queen_step_pseudo_validate(&self, step: &Step) -> Result<Delta, &'static str> {
        let (file_dif, rank_dif) = step.dst - step.src;
        if file_dif == 0 && rank_dif == 0
            || file_dif != 0 && rank_dif != 0 && file_dif.abs() != rank_dif.abs()
        {
            return Err("bad movement");
        }
        if step.promo.is_some() {
            return Err("redundant promotion");
        }
        let victim_loc = if let Some(man) = (1..=file_dif.abs().max(rank_dif.abs()))
            .map(|dif| {
                step.src
                    .with_shift(file_dif.signum() * dif, rank_dif.signum() * dif)
                    .unwrap()
            })
            .find_map(|loc| self.cache.men.iter().find(|man| man.loc == loc))
        {
            if man.loc != step.dst {
                return Err("occupied path");
            }
            if man.tribe == self.cache.turn {
                return Err("ally at destination");
            }
            Some(man.loc)
        } else {
            None
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    pub fn rm(&mut self, loc: Loc) -> Result<(), &'static str> {
        if !self.deltas.is_empty() {
            return Err("evolved");
        }
        let mut buf = None;
        let mut kings_total = [0; 2];
        for (index, man) in self.men0.iter().enumerate() {
            if man.loc == loc {
                buf = Some(index);
            }
            if man.body != Body::King {
                continue;
            }
            if man.tribe == Tribe::Chaos {
                kings_total[0] += 1;
                if buf.is_some_and(|index| self.men0[index].tribe == Tribe::Chaos)
                    && kings_total[0] > 1
                {
                    break;
                }
            } else {
                kings_total[1] += 1;
                if buf.is_some_and(|index| self.men0[index].tribe == Tribe::Order)
                    && kings_total[1] > 1
                {
                    break;
                }
            }
        }
        let index = buf.ok_or("vacant location")?;
        if self.men0[index].body == Body::King
            && (self.men0[index].tribe == Tribe::Chaos && kings_total[0] == 1
                || self.men0[index].tribe == Tribe::Order && kings_total[1] == 1)
        {
            return Err("sole king");
        }
        self.cache.bak.0.swap_remove(index);
        self.cache.men.swap_remove(index);
        self.men0.swap_remove(index);
        Ok(())
    }
    fn rook_step_pseudo_validate(&self, step: &Step) -> Result<Delta, &'static str> {
        let (file_dif, rank_dif) = step.dst - step.src;
        if file_dif == 0 && rank_dif == 0 || file_dif != 0 && rank_dif != 0 {
            return Err("bad movement");
        }
        if step.promo.is_some() {
            return Err("redundant promotion");
        }
        let victim_loc = if let Some(man) = (1..=file_dif.abs().max(rank_dif.abs()))
            .map(|dif| {
                step.src
                    .with_shift(file_dif.signum() * dif, rank_dif.signum() * dif)
                    .unwrap()
            })
            .find_map(|loc| self.cache.men.iter().find(|man| man.loc == loc))
        {
            if man.loc != step.dst {
                return Err("occupied path");
            }
            if man.tribe == self.cache.turn {
                return Err("ally at destination");
            }
            Some(man.loc)
        } else {
            None
        };
        Ok(Delta {
            partner_step: None,
            step: *step,
            victim_loc,
        })
    }
    pub fn state(&self) -> State {
        self.cache.state
    }
    pub fn state_compute(&self) -> Result<State, &'static str> {
        let mut clone = self.clone();
        clone.cache.turn = !self.cache.turn;
        let mut has_valid_step = false;
        let mut is_in_check = false;
        let kings: Vec<_> = self
            .cache
            .men
            .iter()
            .filter(|man| man.body == Body::King)
            .collect();
        for man in &self.cache.men {
            for delta in ('a'..='h')
                .flat_map(|file| {
                    (1..=8).map(move |rank| Step {
                        dst: Loc::new(file, rank).unwrap(),
                        promo: (man.body == Body::Pawn && matches![rank, 1 | 8])
                            .then_some(Body::Queen),
                        src: man.loc,
                    })
                })
                .filter_map(|step| {
                    if man.tribe == self.cache.turn {
                        if kings.iter().any(|man| man.loc == step.dst) {
                            self.step_pseudo_validate(&step).ok()
                        } else {
                            self.step_validate(&step).ok()
                        }
                    } else {
                        clone.step_pseudo_validate(&step).ok()
                    }
                })
            {
                if man.tribe == self.cache.turn {
                    if delta
                        .victim_loc
                        .is_some_and(|loc| kings.iter().any(|man| man.loc == loc))
                    {
                        return Err("king sacrifice");
                    }
                    has_valid_step = true;
                } else if delta
                    .victim_loc
                    .is_some_and(|loc| kings.iter().any(|man| man.loc == loc))
                {
                    is_in_check = true;
                }
            }
        }
        if is_in_check {
            if has_valid_step {
                Ok(State::Check)
            } else {
                Ok(State::Checkmate)
            }
        } else if has_valid_step {
            Ok(State::Neutral)
        } else {
            Ok(State::Stalemate)
        }
    }
    pub fn step_infer(&self, nota: &Nota) -> Result<Step, String> {
        let mut steps = Vec::with_capacity(8);
        for step in self
            .cache
            .men
            .iter()
            .filter(|man| {
                man.body == nota.body
                    && man.tribe == self.cache.turn
                    && nota.src.0.is_none_or(|file| man.loc.file() == file)
                    && nota.src.1.is_none_or(|rank| man.loc.rank() == rank)
            })
            .map(|man| Step {
                dst: nota.dst,
                promo: nota.promo,
                src: man.loc,
            })
        {
            if matches![nota.src, (Some(_), Some(_))] {
                self.step_validate(&step)?;
                steps.push(step);
                break;
            }
            if self.step_validate(&step).is_ok() {
                steps.push(step);
            }
        }
        match steps.len() {
            0 => match nota.src {
                (None, None) => Err(format![
                    "bad notation, do write ..('\x1b[34ma\x1b[39m'..='\x1b[34mh\x1b[39m')('\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m')\"\x1b[34m{}\x1b[39m\"..",
                    nota.dst,
                ]),
                (None, Some(rank)) => Err(format![
                    "bad notation, do write ..('\x1b[34ma\x1b[39m'..='\x1b[34mh\x1b[39m')\"\x1b[34m{}{}\x1b[39m\"..",
                    rank, nota.dst,
                ]),
                (Some(file), None) => Err(format![
                    "bad notation, do write ..'\x1b[34m{}\x1b[39m'('\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m')\"\x1b[34m{}\x1b[39m\"..",
                    file, nota.dst,
                ]),
                (Some(file), Some(rank)) => Err(self
                    .step_validate(&Step {
                        dst: nota.dst,
                        promo: nota.promo,
                        src: Loc::new(file, rank).map_err(|err| format!["source: {err}"])?,
                    })
                    .unwrap_err()),
            },
            1 => Ok(steps[0]),
            _ => match nota.src {
                (None, None) => {
                    let mut is_file_shared = false;
                    let mut is_rank_shared = false;
                    for (index, step) in steps[..steps.len() - 1].iter().enumerate() {
                        for subsequent_step in &steps[index + 1..] {
                            if step.src.file() == subsequent_step.src.file() {
                                is_file_shared = true;
                            } else if step.src.rank() == subsequent_step.src.rank() {
                                is_rank_shared = true;
                            }
                        }
                    }
                    match (is_file_shared, is_rank_shared) {
                        (false, false) => Err(format![
                            "ambiguous file and rank, do write ..({})\"\x1b[34m{}\x1b[39m\"..",
                            steps
                                .into_iter()
                                .map(|step| format![
                                    "'\x1b[34m{}\x1b[39m' | '\x1b[34m{}\x1b[39m'",
                                    step.src.file(),
                                    step.src.rank()
                                ])
                                .collect::<Vec<_>>()
                                .join(" | "),
                            nota.dst,
                        ]),
                        (false, true) => Err(format![
                            "ambiguous file, do write ..({})\"\x1b[34m{}\x1b[39m\"..",
                            steps
                                .into_iter()
                                .map(|step| format!["'\x1b[34m{}\x1b[39m'", step.src.file()])
                                .collect::<Vec<_>>()
                                .join(" | "),
                            nota.dst,
                        ]),
                        (true, false) => Err(format![
                            "ambiguous rank, do write ..({})\"\x1b[34m{}\x1b[39m\"..",
                            steps
                                .into_iter()
                                .map(|step| format!["'\x1b[34m{}\x1b[39m'", step.src.rank()])
                                .collect::<Vec<_>>()
                                .join(" | "),
                            nota.dst,
                        ]),
                        (true, true) => Err(format![
                            "ambiguous file and rank, do write ..({})\"\x1b[34m{}\x1b[39m\"..",
                            steps
                                .into_iter()
                                .map(|step| format!["\"\x1b[34m{}\x1b[39m\"", step.src])
                                .collect::<Vec<_>>()
                                .join(" | "),
                            nota.dst,
                        ]),
                    }
                }
                (None, Some(rank)) => Err(format![
                    "ambiguous file, do write ..({})\"\x1b[34m{}{}\x1b[39m\"..",
                    steps
                        .into_iter()
                        .map(|step| format!["'\x1b[34m{}\x1b[39m'", step.src.file()])
                        .collect::<Vec<_>>()
                        .join(" | "),
                    rank,
                    nota.dst,
                ]),
                (Some(file), None) => Err(format![
                    "ambiguous rank, do write ..'\x1b[34m{}\x1b[39m'({})\"\x1b[34m{}\x1b[39m\"..",
                    file,
                    steps
                        .into_iter()
                        .map(|step| format!["'\x1b[34m{}\x1b[39m'", step.src.rank()])
                        .collect::<Vec<_>>()
                        .join(" | "),
                    nota.dst,
                ]),
                (Some(_), Some(_)) => unreachable![],
            },
        }
    }
    fn step_pseudo_validate(&self, step: &Step) -> Result<Delta, String> {
        let man = self
            .cache
            .men
            .iter()
            .find(|man| man.loc == step.src)
            .ok_or("vacant source")?;
        if man.tribe != self.cache.turn {
            return Err("foe at source".into());
        }
        match man.body {
            Body::Bishop => self.bishop_step_pseudo_validate(step).map_err(Into::into),
            Body::King => self.king_step_pseudo_validate(step),
            Body::Knight => self.knight_step_pseudo_validate(step).map_err(Into::into),
            Body::Pawn => self.pawn_step_pseudo_validate(step),
            Body::Queen => self.queen_step_pseudo_validate(step).map_err(Into::into),
            Body::Rook => self.rook_step_pseudo_validate(step).map_err(Into::into),
        }
    }
    fn step_validate(&self, step: &Step) -> Result<Delta, String> {
        let delta = self.step_pseudo_validate(step)?;
        if delta.partner_step.is_some() {
            let mut clone = self.clone();
            clone.cache.turn = !self.cache.turn;
            let step_dif = step.dst.file() as i8 - step.src.file() as i8;
            if let Some(dif) = (0..=2).find(|dif| {
                let dst = step.src.with_shift(step_dif.signum() * dif, 0).unwrap();
                self.cache
                    .men
                    .iter()
                    .filter(|man| man.tribe != self.cache.turn)
                    .map(|man| Step {
                        dst,
                        promo: (man.body == Body::Pawn && matches![step.src.rank(), 1 | 8])
                            .then_some(Body::Queen),
                        src: man.loc,
                    })
                    .any(|step| clone.step_pseudo_validate(&step).is_ok())
            }) {
                match dif {
                    0 => return Err("castling out of check".into()),
                    1 => return Err("castling through check".into()),
                    _ => return Err("castling into check".into()),
                }
            }
        } else {
            let mut clone = self.clone();
            clone.cache.turn = !clone.cache.turn;
            clone.delta_apply(&delta);
            let kings: Vec<_> = clone
                .cache
                .men
                .iter()
                .filter(|man| man.body == Body::King && man.tribe == self.cache.turn)
                .collect();
            if clone
                .cache
                .men
                .iter()
                .filter(|man| man.tribe != self.cache.turn)
                .any(|man| {
                    kings.iter().any(|king| {
                        clone
                            .step_pseudo_validate(&Step {
                                dst: king.loc,
                                promo: (man.body == Body::Pawn && matches![king.loc.rank(), 1 | 8])
                                    .then_some(Body::Queen),
                                src: man.loc,
                            })
                            .is_ok()
                    })
                })
            {
                return Err("king sacrifice".into());
            }
        }
        Ok(delta)
    }
    pub fn turn(&self) -> Tribe {
        self.cache.turn
    }
    pub fn undo(&mut self, times: u8) {
        self.cache.bak.1 -= times;
        self.cache.men = self.cache.bak.0.clone();
        self.cache.state = State::Neutral;
        if times & 1 == 1 {
            self.cache.turn = !self.cache.turn;
        }
        self.deltas.drain(self.deltas.len() - times as usize..);
        for index in self.deltas.len() - self.cache.bak.1 as usize..self.deltas.len() {
            let delta = self.deltas[index];
            self.delta_apply(&delta);
        }
    }
    pub fn via_delta_evolve(&mut self, delta: &Delta) {
        self.cache.turn = !self.cache.turn;
        self.delta_apply(delta);
        if self.cache.bak.1 == 5 {
            swap(&mut self.cache.bak.0, &mut self.cache.men);
            let delta = self.deltas[self.deltas.len() - self.cache.bak.1 as usize];
            self.delta_apply(&delta);
            swap(&mut self.cache.bak.0, &mut self.cache.men);
        } else {
            self.cache.bak.1 += 1;
        }
        self.cache.state = self.state_compute().unwrap();
        self.deltas.push(*delta);
    }
    pub fn write(&self, writer: &mut impl Write, tribe: Tribe) {
        if tribe == Tribe::Chaos {
            self.chaos_write(writer);
        } else {
            self.order_write(writer);
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nota {
    pub body: Body,
    pub dst: Loc,
    pub promo: Option<Body>,
    pub src: (Option<char>, Option<u8>),
}
impl Serialise for Cache {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4096);
        bytes.push(self.bak.0.len() as _);
        for man in &self.bak.0 {
            bytes.extend(man.to_bytes());
        }
        bytes.push(self.bak.1);
        bytes.push(self.men.len() as _);
        for man in &self.men {
            bytes.extend(man.to_bytes());
        }
        bytes.extend(self.state.to_bytes());
        bytes.extend(self.turn.to_bytes());
        bytes
    }
}
impl Serialise for Cmd {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Draw => vec![0],
            Self::MuteToggle => vec![1],
            Self::Resign => vec![2],
            Self::Takeback => vec![3],
        }
    }
}
impl Serialise for Delta {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(16);
        bytes.extend(self.partner_step.to_bytes());
        bytes.extend(self.step.to_bytes());
        bytes.extend(self.victim_loc.to_bytes());
        bytes
    }
}
impl Serialise for Game {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(4096);
        bytes.extend(self.cache.to_bytes());
        bytes.extend((self.deltas.len() as u16).to_le_bytes());
        for delta in &self.deltas {
            bytes.extend(delta.to_bytes());
        }
        bytes.push(self.men0.len() as _);
        for man in &self.men0 {
            bytes.extend(man.to_bytes());
        }
        bytes
    }
}
impl Serialise for SpectatorInput {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Cmd(cmd) => {
                let mut bytes = vec![0];
                bytes.extend(cmd.to_bytes());
                bytes
            }
            Self::Delta(delta) => {
                let mut bytes = vec![1];
                bytes.extend(delta.to_bytes());
                bytes
            }
        }
    }
}
impl Serialise for State {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Check => vec![0],
            Self::Checkmate => vec![1],
            Self::Neutral => vec![2],
            Self::Stalemate => vec![3],
        }
    }
}
impl Serialise for Step {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(8);
        bytes.extend(self.dst.to_bytes());
        bytes.extend(self.promo.to_bytes());
        bytes.extend(self.src.to_bytes());
        bytes
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SpectatorInput {
    Cmd(Cmd),
    Delta(Delta),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Check,
    Checkmate,
    Neutral,
    Stalemate,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub dst: Loc,
    pub promo: Option<Body>,
    pub src: Loc,
}
impl TryFrom<&str> for Cmd {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty string".into());
        }
        if value == Self::Draw.to_string() {
            Ok(Self::Draw)
        } else if value == Self::MuteToggle.to_string() {
            Ok(Self::MuteToggle)
        } else if value == Self::Resign.to_string() {
            Ok(Self::Resign)
        } else if value == Self::Takeback.to_string() {
            Ok(Self::Takeback)
        } else {
            Err(format![
                "bad string, do write \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\"",
                Self::Draw,
                Self::MuteToggle,
                Self::Resign,
                Self::Takeback,
            ])
        }
    }
}
