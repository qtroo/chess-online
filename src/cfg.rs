use crate::man::{Body, Tribe};
use serde::Deserialize;
use std::{collections::HashMap, env::var, path::Path, sync::OnceLock};
use tokio::fs;
pub static CFG: OnceLock<Cfg> = OnceLock::new();
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Cfg {
    port: Option<u16>,
    sym_enc: Option<SymEnc>,
}
impl Cfg {
    const DEFAULT_PORT: u16 = 5435;
    pub async fn parse() -> Result<Self, String> {
        let string = if let Ok(string) = var("XDG_CONFIG_HOME") {
            string
        } else {
            var("HOME").map_err(|err| format!["$HOME variable: {err}"])? + "/.config"
        } + "/chess-online/cfg.toml";
        if !Path::new(&string).exists() {
            return Ok(Default::default());
        }
        toml::from_slice(&fs::read(string).await.map_err(|err| err.to_string())?)
            .map_err(|err| err.to_string())
    }
    pub fn port(&self) -> u16 {
        self.port.unwrap_or(Self::DEFAULT_PORT)
    }
    pub fn sym_enc(&self) -> SymEnc {
        self.sym_enc.clone().unwrap_or_default()
    }
}
impl Default for Cfg {
    fn default() -> Self {
        Self {
            port: Some(Self::DEFAULT_PORT),
            sym_enc: Some(Default::default()),
        }
    }
}
impl Default for SymEnc {
    fn default() -> Self {
        Self {
            chaos: Self::default_chaos(),
            order: Self::default_order(),
        }
    }
}
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct SymEnc {
    chaos: HashMap<Body, char>,
    order: HashMap<Body, char>,
}
impl SymEnc {
    fn default_chaos() -> HashMap<Body, char> {
        let mut map = HashMap::new();
        map.insert(Body::Bishop, '♝');
        map.insert(Body::King, '♚');
        map.insert(Body::Knight, '♞');
        map.insert(Body::Pawn, '♟');
        map.insert(Body::Queen, '♛');
        map.insert(Body::Rook, '♜');
        map
    }
    fn default_order() -> HashMap<Body, char> {
        let mut map = HashMap::new();
        map.insert(Body::Bishop, '♗');
        map.insert(Body::King, '♔');
        map.insert(Body::Knight, '♘');
        map.insert(Body::Pawn, '♙');
        map.insert(Body::Queen, '♕');
        map.insert(Body::Rook, '♖');
        map
    }
    pub fn get(&self, tribe: Tribe, body: Body) -> char {
        if tribe == Tribe::Chaos {
            self.chaos
                .get(&body)
                .map_or_else(|| *Self::default_chaos().get(&body).unwrap(), |sym| *sym)
        } else {
            self.order
                .get(&body)
                .map_or_else(|| *Self::default_order().get(&body).unwrap(), |sym| *sym)
        }
    }
}
