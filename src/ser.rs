use core::{fmt::Display, time::Duration};
pub trait Deserialise {
    type Err;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err>
    where
        Self: Sized;
}
impl Deserialise for Duration {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        Ok((
            Self::new(
                u64::from_le_bytes(
                    bytes
                        .get(..8)
                        .ok_or("insufficient bytes for\x1b[34m secs\x1b[39m")?
                        .try_into()
                        .unwrap(),
                ),
                u32::from_le_bytes(
                    bytes
                        .get(8..12)
                        .ok_or("insufficient bytes for\x1b[34m nanos\x1b[39m")?
                        .try_into()
                        .unwrap(),
                ),
            ),
            12,
        ))
    }
}
impl<This: Deserialise<Err: Display>> Deserialise for Option<This> {
    type Err = String;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte for variant")? {
            0 => Ok((None, 1)),
            1 => {
                let (this, index) = Deserialise::from_bytes(&bytes[1..])
                    .map_err(|err| format!["\x1b[34mSome\x1b[39m(): {err}"])?;
                Ok((Some(this), index + 1))
            }
            _ => Err("bad byte for variant".into()),
        }
    }
}
impl Deserialise for bool {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((false, 1)),
            1 => Ok((true, 1)),
            _ => Err("bad byte"),
        }
    }
}
pub trait Serialise {
    fn to_bytes(&self) -> Vec<u8>;
}
impl Serialise for Duration {
    fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(12);
        bytes.extend(self.as_secs().to_le_bytes());
        bytes.extend(self.subsec_nanos().to_le_bytes());
        bytes
    }
}
impl<This: Serialise> Serialise for Option<This> {
    fn to_bytes(&self) -> Vec<u8> {
        if let Some(this) = self {
            let mut bytes = vec![1];
            bytes.extend(this.to_bytes());
            bytes
        } else {
            vec![0]
        }
    }
}
impl Serialise for bool {
    fn to_bytes(&self) -> Vec<u8> {
        vec![(*self).into()]
    }
}
