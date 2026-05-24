use crate::{
    cfg::CFG,
    game::{self, ActorInput, SpectatorInput, State},
    net::{consent_live_receive, play_live_receive, receive, transmit},
    play::{Play, clock_write},
    prompt::{
        actor_input_prompt, consent_live_prompt, game_cmd_prompt, node_prompt, play_live_prompt,
        prompt,
    },
    ser::{Deserialise, Serialise},
    terminal::Txs,
};
use core::{
    fmt::{self, Display, Formatter},
    ops::ControlFlow,
    time::Duration,
};
use std::time::Instant;
use tokio::{
    net::{TcpListener, TcpStream},
    select,
    sync::mpsc,
    time::sleep,
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Consent {
    Accept,
    Decline,
}
impl Deserialise for Consent {
    type Err = &'static str;
    fn from_bytes(bytes: &[u8]) -> Result<(Self, usize), Self::Err> {
        match bytes.first().ok_or("no byte")? {
            0 => Ok((Self::Accept, 1)),
            1 => Ok((Self::Decline, 1)),
            _ => Err("bad byte"),
        }
    }
}
impl Display for Consent {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::Accept {
            write![f, "accept"]
        } else {
            write![f, "decline"]
        }
    }
}
impl Display for Node {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        if *self == Self::Client {
            write![f, "client"]
        } else {
            write![f, "server"]
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Node {
    Client,
    Server,
}
impl Serialise for Consent {
    fn to_bytes(&self) -> Vec<u8> {
        if *self == Self::Accept {
            vec![0]
        } else {
            vec![1]
        }
    }
}
impl TryFrom<&str> for Consent {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty string".into());
        }
        if value == Self::Accept.to_string() {
            Ok(Self::Accept)
        } else if value == Self::Decline.to_string() {
            Ok(Self::Decline)
        } else {
            Err(format![
                "bad string, do write \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\"",
                Self::Accept,
                Self::Decline,
            ])
        }
    }
}
impl TryFrom<&str> for Node {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Err("empty string".into());
        }
        if value == Self::Client.to_string() {
            Ok(Self::Client)
        } else if value == Self::Server.to_string() {
            Ok(Self::Server)
        } else {
            Err(format![
                "bad string, do write \"\x1b[34m{}\x1b[39m\" | \"\x1b[34m{}\x1b[39m\"",
                Self::Client,
                Self::Server,
            ])
        }
    }
}
async fn actor_handle(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
    play: &mut Play,
) -> Result<ControlFlow<(), ()>, String> {
    let mut buf = [0];
    loop {
        select![
            biased;
            result = actor_input_prompt(stdin_rx, &txs.log, &txs.prompt) => {
                let ControlFlow::Continue(input) = result? else {
                    _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: unbreakable prompt\n".into()).await;
                    continue;
                };
                match input {
                    ActorInput::Cmd(cmd @ game::Cmd::Draw) => {
                        transmit(stream, &SpectatorInput::Cmd(cmd).to_bytes()).await?;
                        if consent_live_receive(stream, stdin_rx, &txs.log).await? == ControlFlow::Continue(Consent::Accept) {
                            _ = txs.log.send("You drew\n".into()).await;
                            break Ok(ControlFlow::Break(()));
                        }
                    }
                    ActorInput::Cmd(cmd @ game::Cmd::Resign) => {
                        transmit(stream, &SpectatorInput::Cmd(cmd).to_bytes()).await?;
                        _ = txs.log.send("You lost\n".into()).await;
                        break Ok(ControlFlow::Break(()));
                    }
                    ActorInput::Cmd(cmd @ game::Cmd::Takeback) => {
                        if play.game.bak_depth() <= 1 {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: insufficient backup depth\n".into()).await;
                            continue;
                        }
                        transmit(stream, &SpectatorInput::Cmd(cmd).to_bytes()).await?;
                        if consent_live_receive(stream, stdin_rx, &txs.log).await? == ControlFlow::Continue(Consent::Accept) {
                            play.game.undo(2);
                            break Ok(ControlFlow::Continue(()));
                        }
                    }
                    ActorInput::Cmd(cmd @ game::Cmd::MuteToggle) => transmit(stream, &SpectatorInput::Cmd(cmd).to_bytes()).await?,
                    ActorInput::Nota(nota) => {
                        let step = match play.game.step_infer(&nota) {
                            Err(err) => {
                                _ = txs.log.send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"]).await;
                                continue;
                            }
                            Ok(step) => step,
                        };
                        transmit(stream, &SpectatorInput::Delta(play.game.evolve(&step).unwrap()).to_bytes()).await?;
                        let mut writer = String::with_capacity(64);
                        play.game.last_step_write(&mut writer).unwrap();
                        _ = txs.evolutions.send(writer + "\n").await;
                        match play.game.state() {
                            State::Checkmate => {
                                let mut writer = String::with_capacity(1024);
                                play.game_write(&mut writer);
                                _ = txs.game.send(writer);
                                _ = txs.log.send("You won\n".into()).await;
                                break Ok(ControlFlow::Break(()));
                            }
                            State::Stalemate => {
                                let mut writer = String::with_capacity(1024);
                                play.game_write(&mut writer);
                                _ = txs.game.send(writer);
                                _ = txs.log.send("You drew\n".into()).await;
                                break Ok(ControlFlow::Break(()));
                            }
                            _ => break Ok(ControlFlow::Continue(())),
                        }
                    }
                }
            }
            result = receive(stream, &mut buf) => {
                match Deserialise::from_bytes(&buf[..result?]).map_err(|err| format!["deserialising: {err}"])?.0 {
                    game::Cmd::Draw => {
                        _ = txs.log.send("draw offered\n".into()).await;
                        if consent_live_prompt(stream, stdin_rx, &txs.log, &txs.prompt).await? == ControlFlow::Continue(Consent::Accept) {
                            _ = txs.log.send("You drew\n".into()).await;
                            break Ok(ControlFlow::Break(()));
                        }
                    }
                    game::Cmd::Resign => {
                        _ = txs.log.send("resigned, You won\n".into()).await;
                        break Ok(ControlFlow::Break(()))
                    }
                    game::Cmd::Takeback => {
                        _ = txs.log.send("takeback offered\n".into()).await;
                        if consent_live_prompt(stream, stdin_rx, &txs.log, &txs.prompt).await? == ControlFlow::Continue(Consent::Accept) {
                            play.game.undo(1);
                            break Ok(ControlFlow::Continue(()));
                        }
                    }
                    game::Cmd::MuteToggle => {
                        play.is_muted = !play.is_muted;
                        if play.is_muted {
                            _ = txs.log.send("\x1b[31mmuted\x1b[39m\n".into()).await;
                        } else {
                            _ = txs.log.send("\x1b[32munmuted\x1b[39m\n".into()).await;
                        }
                    }
                }
            }
        ];
    }
}
async fn client_handle(
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
) -> Result<ControlFlow<(), ()>, String> {
    let (mut stream, mut play) = loop {
        let mut stream = 'a: loop {
            _ = txs.prompt.send("address".into());
            let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
                _ = txs.prompt.send(String::new());
                return Ok(ControlFlow::Break(()));
            };
            _ = txs.prompt.send(String::new());
            _ = txs.log.send("connecting...\n".into()).await;
            loop {
                select![
                    biased;
                    result = TcpStream::connect(format!["{}:{}", string, CFG.get_or_init(Default::default).port()]) => {
                        match result {
                            Err(err) => {
                                _ = txs.log.send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"]).await;
                                break;
                            }
                            Ok(stream) => break 'a stream,
                        }
                    }
                    result = prompt(stdin_rx) => {
                        if result?.is_continue() {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: redundant string\n".into()).await;
                            continue;
                        }
                        continue 'a;
                    }
                ];
            }
        };
        if let ControlFlow::Continue(play) = play_live_receive(&mut stream, stdin_rx, txs).await? {
            break (stream, play);
        }
    };
    start(&mut stream, stdin_rx, txs, &mut play).await?;
    Ok(ControlFlow::Continue(()))
}
pub async fn run(stdin_rx: &mut mpsc::Receiver<String>, txs: &Txs) -> Result<(), String> {
    while let ControlFlow::Continue(node) = node_prompt(stdin_rx, &txs.log, &txs.prompt).await? {
        if node == Node::Client {
            if client_handle(stdin_rx, txs).await?.is_continue() {
                break;
            }
        } else if server_handle(stdin_rx, txs).await?.is_continue() {
            break;
        }
    }
    Ok(())
}
async fn server_handle(
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
) -> Result<ControlFlow<(), ()>, String> {
    let rx =
        match TcpListener::bind(format!["0:{}", CFG.get_or_init(Default::default).port()]).await {
            Err(err) => {
                _ = txs
                    .log
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
                return Ok(ControlFlow::Break(()));
            }
            Ok(rx) => rx,
        };
    let (mut stream, mut play) = loop {
        _ = txs.log.send("accepting...\n".into()).await;
        let mut stream = loop {
            select![
                biased;
                result = prompt(stdin_rx) => {
                    if result?.is_continue() {
                        _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: redundant string\n".into()).await;
                        continue;
                    }
                    return Ok(ControlFlow::Break(()));
                }
                result = rx.accept() => {
                    match result {
                        Err(err) => {
                            _ = txs.log.send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"]).await;
                        }
                        Ok((stream, _)) => break stream,
                    }
                }
            ];
        };
        if let ControlFlow::Continue(play) = play_live_prompt(&mut stream, stdin_rx, txs).await? {
            break (stream, play);
        }
    };
    start(&mut stream, stdin_rx, txs, &mut play).await?;
    Ok(ControlFlow::Continue(()))
}
async fn spectator_handle(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
    play: &mut Play,
) -> Result<ControlFlow<(), ()>, String> {
    let mut buf = [0; 16];
    let mut was_draw_declined = false;
    let mut was_takeback_declined = false;
    loop {
        _ = txs.log.send("input receiving...\n".into()).await;
        select![
            biased;
            result = game_cmd_prompt(stdin_rx, &txs.log, &txs.prompt) => {
                let ControlFlow::Continue(cmd) = result? else {
                    _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: unbreakable prompt\n".into()).await;
                    continue;
                };
                match cmd {
                    cmd @ game::Cmd::Draw => {
                        if play.is_muted {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: muted\n".into()).await;
                            continue;
                        }
                        if was_draw_declined {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: draw declined\n".into()).await;
                            continue;
                        }
                        transmit(stream, &cmd.to_bytes()).await?;
                        if consent_live_receive(stream, stdin_rx, &txs.log).await? == ControlFlow::Continue(Consent::Accept) {
                            _ = txs.log.send("You drew\n".into()).await;
                            break Ok(ControlFlow::Break(()));
                        }
                        was_draw_declined = true;
                    }
                    cmd @ game::Cmd::Resign => {
                        transmit(stream, &cmd.to_bytes()).await?;
                        _ = txs.log.send("You lost\n".into()).await;
                        break Ok(ControlFlow::Break(()));
                    }
                    cmd @ game::Cmd::Takeback => {
                        if play.is_muted {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: muted\n".into()).await;
                            continue;
                        }
                        if was_takeback_declined {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: takeback declined\n".into()).await;
                            continue;
                        }
                        if play.game.bak_depth() == 0 {
                            _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: insufficient backup depth\n".into()).await;
                            continue;
                        }
                        transmit(stream, &cmd.to_bytes()).await?;
                        if consent_live_receive(stream, stdin_rx, &txs.log).await? == ControlFlow::Continue(Consent::Accept) {
                            play.game.undo(1);
                            break Ok(ControlFlow::Continue(()));
                        }
                        was_takeback_declined = true;
                    }
                    cmd @ game::Cmd::MuteToggle => transmit(stream, &cmd.to_bytes()).await?,
                }
            }
            result = receive(stream, &mut buf) => {
                match Deserialise::from_bytes(&buf[..result?]).map_err(|err| format!["deserialising: {err}"])?.0 {
                    SpectatorInput::Cmd(game::Cmd::Draw) => {
                        _ = txs.log.send("draw offered\n".into()).await;
                        if consent_live_prompt(stream, stdin_rx, &txs.log, &txs.prompt).await? == ControlFlow::Continue(Consent::Accept) {
                            _ = txs.log.send("You drew\n".into()).await;
                            break Ok(ControlFlow::Break(()));
                        }
                    }
                    SpectatorInput::Cmd(game::Cmd::Resign) => {
                        _ = txs.log.send("resigned, You won\n".into()).await;
                        break Ok(ControlFlow::Break(()));
                    }
                    SpectatorInput::Cmd(game::Cmd::Takeback) => {
                        _ = txs.log.send("takeback offered\n".into()).await;
                        if consent_live_prompt(stream, stdin_rx, &txs.log, &txs.prompt).await? == ControlFlow::Continue(Consent::Accept) {
                            play.game.undo(2);
                            break Ok(ControlFlow::Continue(()));
                        }
                    }
                    SpectatorInput::Cmd(game::Cmd::MuteToggle) => {
                        play.is_muted = !play.is_muted;
                        if play.is_muted {
                            _ = txs.log.send("\x1b[31mmuted\x1b[39m\n".into()).await;
                        } else {
                            _ = txs.log.send("\x1b[32munmuted\x1b[39m\n".into()).await;
                        }
                    }
                    SpectatorInput::Delta(delta) => {
                        play.game.via_delta_evolve(&delta);
                        let mut writer = String::with_capacity(64);
                        play.game.last_step_write(&mut writer).unwrap();
                        _ = txs.evolutions.send(writer + "\n").await;
                        match play.game.state() {
                            State::Checkmate => {
                                let mut writer = String::with_capacity(1024);
                                play.game_write(&mut writer);
                                _ = txs.game.send(writer);
                                _ = txs.log.send("You lost\n".into()).await;
                                break Ok(ControlFlow::Break(()));
                            }
                            State::Stalemate => {
                                let mut writer = String::with_capacity(1024);
                                play.game_write(&mut writer);
                                _ = txs.game.send(writer);
                                _ = txs.log.send("You drew\n".into()).await;
                                break Ok(ControlFlow::Break(()));
                            }
                            _ => break Ok(ControlFlow::Continue(())),
                        }
                    }
                }
            }
        ];
    }
}
async fn start(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
    play: &mut Play,
) -> Result<(), String> {
    loop {
        let mut writer = String::with_capacity(16);
        play.foe_clock_write(&mut writer);
        _ = txs.foe_clock.send(writer);
        let mut writer = String::with_capacity(1024);
        play.game_write(&mut writer);
        _ = txs.game.send(writer);
        let mut writer = String::with_capacity(16);
        play.your_clock_write(&mut writer);
        _ = txs.your_clock.send(writer);
        let instant = Instant::now();
        if play.tribe == play.game.turn() {
            select![
                biased;
                () = {
                    let stopped_clock = play.clocks.0;
                    async move {
                        while let clock = stopped_clock.saturating_sub(instant.elapsed()) && !clock.is_zero() {
                            let mut writer = String::with_capacity(16);
                            clock_write(&mut writer, clock);
                            _ = txs.your_clock.send(writer);
                            if clock.as_secs() == 0 {
                                sleep(Duration::from_millis(100).min(clock)).await;
                            } else {
                                sleep(Duration::from_secs(1)).await;
                            }
                        }
                    }
                } => {
                    _ = txs.log.send("You lost\n".into()).await;
                    sleep(Duration::from_secs(1)).await;
                    break;
                }
                result = actor_handle(stream, stdin_rx, txs, play) => {
                    if result?.is_break() { break; }
                    play.clocks.0 -= instant.elapsed();
                    transmit(stream, &play.clocks.0.to_bytes()).await?;
                }
            ];
        } else {
            select![
                biased;
                () = {
                    let stopped_clock = play.clocks.1;
                    async move {
                        while let clock = stopped_clock.saturating_sub(instant.elapsed()) && !clock.is_zero() {
                            let mut writer = String::with_capacity(16);
                            clock_write(&mut writer, clock);
                            _ = txs.foe_clock.send(writer);
                            if clock.as_secs() == 0 {
                                sleep(Duration::from_millis(100).min(clock)).await;
                            } else {
                                sleep(Duration::from_secs(1)).await;
                            }
                        }
                    }
                } => {
                    _ = txs.log.send("You won\n".into()).await;
                    sleep(Duration::from_secs(1)).await;
                    break;
                }
                result = spectator_handle(stream, stdin_rx, txs, play) => {
                    if result?.is_break() { break; }
                    let mut buf = [0; 12];
                    let index = receive(stream, &mut buf).await?;
                    play.clocks.1 = Deserialise::from_bytes(&buf[..index]).map_err(|err| format!["deserialising: {err}"])?.0;
                }
            ];
        }
    }
    Ok(())
}
