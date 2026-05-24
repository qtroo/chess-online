use crate::{
    game::{self, ActorInput, Nota, State},
    man::{Body, Loc, Man, Tribe},
    net::{consent_live_receive, transmit},
    play::{self, Play},
    run::{Consent, Node},
    ser::{Deserialise, Serialise as _},
    terminal::Txs,
};
use core::{ops::ControlFlow, time::Duration};
use tokio::{
    fs::File,
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpStream,
    select,
    sync::{mpsc, watch},
};
fn actor_input_parse(str: &str) -> Result<ActorInput, String> {
    let mut chars = str.chars();
    if chars.next() == Some('/') {
        return Ok(ActorInput::Cmd(chars.as_str().try_into()?));
    }
    Ok(ActorInput::Nota(nota_parse(str)?))
}
pub async fn actor_input_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), ActorInput>, &'static str> {
    _ = prompt_tx.send("input".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match actor_input_parse(&string) {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(input) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(input));
            }
        }
    }
}
fn body_and_loc_parse(str: &str) -> Result<(Body, Loc), String> {
    let mut chars = str.chars().peekable();
    let body = Body::from_sym(*chars.peek().ok_or("no character for file")?)
        .inspect(|_| _ = chars.next())
        .unwrap_or(Body::Pawn);
    let file = match chars.next().ok_or("no character for file")? {
        char @ 'a'..='h' => char,
        char => {
            return Err(format![
                "bad character for file '\x1b[34m{char}\x1b[39m', do write '\x1b[34ma\x1b[39m'..='\x1b[34mh\x1b[39m'",
            ]);
        }
    };
    let rank = match chars.next().ok_or("no character for rank")? {
        char @ '1'..='8' => char as u8 - b'0',
        char => {
            return Err(format![
                "bad character for rank '\x1b[34m{char}\x1b[39m', do write '\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m'",
            ]);
        }
    };
    if let Some(char) = chars.next() {
        return Err(format![
            "redundant string \"\x1b[34m{}{}\x1b[39m\"",
            char,
            chars.collect::<String>(),
        ]);
    }
    Ok((body, Loc::new(file, rank).unwrap()))
}
async fn body_and_loc_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), (Body, Loc)>, &'static str> {
    _ = prompt_tx.send("body and location".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match body_and_loc_parse(&string) {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok((body, loc)) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue((body, loc)));
            }
        }
    }
}
fn clock_parse(str: &str) -> Result<Duration, String> {
    let mut secs = 0;
    let sections: Vec<_> = str.split(':').collect();
    if !matches![sections.len(), 2 | 3] {
        return Err("bad sections total".into());
    }
    for (index, str) in sections
        .iter()
        .enumerate()
        .filter(|(_, str)| !str.is_empty())
    {
        let u64: u64 = str
            .parse()
            .map_err(|err| format!["section\x1b[34m {}\x1b[39m: {}", index + 1, err])?;
        if (sections.len() == 2 || index != 0) && !matches![u64, ..60] {
            return Err(format![
                "bad section\x1b[34m {}\x1b[39m, do write  ..\x1b[34m60\x1b[39m",
                index + 1,
            ]);
        }
        secs += 60u64.pow((sections.len() - index - 1) as _) * u64;
    }
    Ok(Duration::from_secs(secs))
}
async fn clock_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Duration>, &'static str> {
    _ = prompt_tx.send("clock".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match clock_parse(&string) {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(clock) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(clock));
            }
        }
    }
}
pub async fn consent_live_prompt(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Consent>, String> {
    let mut buf = [0];
    select![
        biased;
        result = consent_prompt(stdin_rx, log_tx, prompt_tx) => {
            let option = result?.continue_value();
            transmit(stream, &option.to_bytes()).await?;
            let Some(consent) = option else {
                return Ok(ControlFlow::Break(()));
            };
            Ok(ControlFlow::Continue(consent))
        }
        result = stream.read(&mut buf) => {
            result.map_err(|err| err.to_string())?;
            _ = log_tx.send("broken\n".into()).await;
            Ok(ControlFlow::Break(()))
        }
    ]
}
async fn consent_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Consent>, &'static str> {
    _ = prompt_tx.send("consent".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match (&*string).try_into() {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(consent) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(consent));
            }
        }
    }
}
pub async fn game_cmd_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), game::Cmd>, &'static str> {
    _ = prompt_tx.send("command".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match (&*string).try_into() {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(cmd) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(cmd));
            }
        }
    }
}
fn loc_parse(str: &str) -> Result<Loc, String> {
    let mut chars = str.chars();
    let file = match chars.next().ok_or("no character for file")? {
        char @ 'a'..='h' => char,
        char => {
            return Err(format![
                "bad character for file '\x1b[34m{char}\x1b[39m', do write '\x1b[34ma\x1b[39m'..='\x1b[34mh\x1b[39m'",
            ]);
        }
    };
    let rank = match chars.next().ok_or("no character for rank")? {
        char @ '1'..='8' => char as u8 - b'0',
        char => {
            return Err(format![
                "bad character for rank '\x1b[34m{char}\x1b[39m', do write '\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m'",
            ]);
        }
    };
    let str = chars.as_str();
    if !str.is_empty() {
        return Err(format!["redundant string \"\x1b[34m{str}\x1b[39m\""]);
    }
    Ok(Loc::new(file, rank).unwrap())
}
async fn loc_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Loc>, &'static str> {
    _ = prompt_tx.send("location".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match loc_parse(&string) {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(loc) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(loc));
            }
        }
    }
}
async fn man_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Man>, &'static str> {
    loop {
        let ControlFlow::Continue(tribe) = tribe_prompt(stdin_rx, log_tx, prompt_tx).await? else {
            break Ok(ControlFlow::Break(()));
        };
        if let ControlFlow::Continue((body, loc)) =
            body_and_loc_prompt(stdin_rx, log_tx, prompt_tx).await?
        {
            break Ok(ControlFlow::Continue(Man { body, loc, tribe }));
        }
    }
}
pub async fn node_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Node>, &'static str> {
    _ = prompt_tx.send("node".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match (&*string).try_into() {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(node) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(node));
            }
        }
    }
}
fn nota_parse(str: &str) -> Result<Nota, String> {
    let mut chars = str.chars().peekable();
    let body = Body::from_sym(*chars.peek().ok_or("no character for destination file")?)
        .inspect(|_| _ = chars.next())
        .unwrap_or(Body::Pawn);
    let file = if let &char @ 'a'..='h' = chars.peek().ok_or("no character for destination file")? {
        chars.next();
        Some(char)
    } else {
        None
    };
    let rank = match chars.peek() {
        None if file.is_some() => return Err("no character for destination rank".into()),
        None => return Err("no character for destination file".into()),
        Some(&char @ '1'..='8') => {
            chars.next();
            Some(char as u8 - b'0')
        }
        Some(_) => None,
    };
    let (dst, src) = match chars.peek() {
        None => (
            Loc::new(file.ok_or("no character for destination file")?, rank.ok_or("no character for destination rank")?).unwrap(),
            (None, None),
        ),
        Some(&dst_file @ 'a'..='h') => {
            chars.next();
            let dst_rank = match chars.next().ok_or("no character for destination rank")? {
                char @ '1'..='8' => char as u8 - b'0',
                char => {
                    return Err(format![
                        "bad character for destination rank '\x1b[34m{char}\x1b[39m', do write '\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m'",
                    ]);
                }
            };
            (Loc::new(dst_file, dst_rank).unwrap(), (file, rank))
        }
        Some(char) => (
            Loc::new(
                file.ok_or(format![
                    "bad character for destination file '\x1b[34m{char}\x1b[39m', do write '\x1b[34ma\x1b[39m'..='\x1b[34mh\x1b[39m'",
                ])?,
                rank.ok_or(format![
                    "bad character for destination rank '\x1b[34m{char}\x1b[39m', do write '\x1b[34m1\x1b[39m'..='\x1b[34m8\x1b[39m'",
                ])?,
            )
            .unwrap(),
            (None, None),
        ),
    };
    let promo = match chars.next() {
        None => None,
        Some('=') => {
            let char = chars.next().ok_or("no character for promotion")?;
            Some(Body::from_sym(char).ok_or(format![
                "bad character for promotion '\x1b[34m{char}\x1b[39m'",
            ])?)
        }
        Some(char) => {
            return Err(format![
                "redundant string \"\x1b[34m{}{}\x1b[39m\"",
                char,
                chars.collect::<String>(),
            ]);
        }
    };
    Ok(Nota {
        body,
        dst,
        promo,
        src,
    })
}
async fn nota_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Nota>, &'static str> {
    _ = prompt_tx.send("notation".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match nota_parse(&string) {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(nota) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(nota));
            }
        }
    }
}
async fn play_cmd_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), play::Cmd>, &'static str> {
    _ = prompt_tx.send("command".into());
    loop {
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match (&*string).try_into() {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(cmd) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(cmd));
            }
        }
    }
}
pub async fn play_live_prompt(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
) -> Result<ControlFlow<(), Play>, String> {
    let mut buf = [0];
    loop {
        select![
            biased;
            result = play_prompt(stdin_rx, txs) => {
                let option = result?.continue_value();
                transmit(stream, &option.to_bytes()).await?;
                let Some(play) = option else {
                    _ = txs.foe_clock.send(String::new());
                    _ = txs.game.send(String::new());
                    _ = txs.your_clock.send(String::new());
                    break Ok(ControlFlow::Break(()));
                };
                if consent_live_receive(stream, stdin_rx, &txs.log).await? == ControlFlow::Continue(Consent::Accept) {
                    break Ok(ControlFlow::Continue(play));
                }
            }
            result = stream.read(&mut buf) => {
                result.map_err(|err| err.to_string())?;
                _ = txs.foe_clock.send(String::new());
                _ = txs.game.send(String::new());
                _ = txs.log.send("broken\n".into()).await;
                _ = txs.your_clock.send(String::new());
                break Ok(ControlFlow::Break(()));
            }
        ];
    }
}
async fn play_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
) -> Result<ControlFlow<(), Play>, &'static str> {
    let mut play = Play::default();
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
        let ControlFlow::Continue(cmd) = play_cmd_prompt(stdin_rx, &txs.log, &txs.prompt).await?
        else {
            break Ok(ControlFlow::Break(()));
        };
        match cmd {
            play::Cmd::Add => loop {
                let ControlFlow::Continue(man) =
                    man_prompt(stdin_rx, &txs.log, &txs.prompt).await?
                else {
                    break;
                };
                if let Err(err) = play.game.add(&man) {
                    _ = txs
                        .log
                        .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                        .await;
                    continue;
                }
                break;
            },
            play::Cmd::Clocks => loop {
                let ControlFlow::Continue(my_clock) =
                    clock_prompt(stdin_rx, &txs.log, &txs.prompt).await?
                else {
                    break;
                };
                play.clocks.0 = my_clock;
                let ControlFlow::Continue(foe_clock) =
                    clock_prompt(stdin_rx, &txs.log, &txs.prompt).await?
                else {
                    continue;
                };
                play.clocks.1 = foe_clock;
                break;
            },
            play::Cmd::Default => play = Default::default(),
            play::Cmd::Evolve => loop {
                let ControlFlow::Continue(nota) =
                    nota_prompt(stdin_rx, &txs.log, &txs.prompt).await?
                else {
                    break;
                };
                let step = match play.game.step_infer(&nota) {
                    Err(err) => {
                        _ = txs
                            .log
                            .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                            .await;
                        continue;
                    }
                    Ok(step) => step,
                };
                if let Err(err) = play.game.evolve(&step) {
                    _ = txs
                        .log
                        .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                        .await;
                    continue;
                }
                break;
            },
            play::Cmd::Export => loop {
                _ = txs.prompt.send("path".into());
                let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
                    _ = txs.prompt.send(String::new());
                    break;
                };
                _ = txs.prompt.send(String::new());
                let mut file = match File::create(string).await {
                    Err(err) => {
                        _ = txs
                            .log
                            .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                            .await;
                        continue;
                    }
                    Ok(file) => file,
                };
                if let Err(err) = file.write_all(&play.to_bytes()).await {
                    _ = txs
                        .log
                        .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                        .await;
                    continue;
                }
                break;
            },
            play::Cmd::Import => loop {
                _ = txs.prompt.send("path".into());
                let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
                    _ = txs.prompt.send(String::new());
                    break;
                };
                _ = txs.prompt.send(String::new());
                let mut file = match File::open(string).await {
                    Err(err) => {
                        _ = txs
                            .log
                            .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                            .await;
                        continue;
                    }
                    Ok(file) => file,
                };
                let mut buf = Vec::with_capacity(4096);
                let index = match file.read_to_end(&mut buf).await {
                    Err(err) => {
                        _ = txs
                            .log
                            .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                            .await;
                        continue;
                    }
                    Ok(index) => index,
                };
                let import_play = match Deserialise::from_bytes(&buf[..index]) {
                    Err(err) => {
                        _ = txs
                            .log
                            .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                            .await;
                        continue;
                    }
                    Ok((play, _)) => play,
                };
                play = import_play;
                break;
            },
            play::Cmd::Rm => loop {
                let ControlFlow::Continue(loc) =
                    loc_prompt(stdin_rx, &txs.log, &txs.prompt).await?
                else {
                    break;
                };
                if let Err(err) = play.game.rm(loc) {
                    _ = txs
                        .log
                        .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                        .await;
                    continue;
                }
                break;
            },
            play::Cmd::Start => match play.game.state_compute() {
                Err(err) => {
                    _ = txs
                        .log
                        .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                        .await;
                }
                Ok(State::Checkmate | State::Stalemate) => {
                    _ = txs
                        .log
                        .send("\x1b[1;31merror\x1b[22;39m: finished\n".into())
                        .await;
                }
                Ok(_) => break Ok(ControlFlow::Continue(play)),
            },
            play::Cmd::TribeToggle => play.tribe = !play.tribe,
        }
    }
}
pub async fn prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
) -> Result<ControlFlow<(), String>, &'static str> {
    match stdin_rx
        .recv()
        .await
        .ok_or("standard input channel shutdown")?
        .trim()
    {
        "/break" => Ok(ControlFlow::Break(())),
        str => Ok(ControlFlow::Continue(str.into())),
    }
}
async fn tribe_prompt(
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
    prompt_tx: &watch::Sender<String>,
) -> Result<ControlFlow<(), Tribe>, &'static str> {
    loop {
        _ = prompt_tx.send("tribe".into());
        let ControlFlow::Continue(string) = prompt(stdin_rx).await? else {
            _ = prompt_tx.send(String::new());
            break Ok(ControlFlow::Break(()));
        };
        match (&*string).try_into() {
            Err(err) => {
                _ = log_tx
                    .send(format!["\x1b[1;31merror\x1b[22;39m: {err}\n"])
                    .await;
            }
            Ok(cmd) => {
                _ = prompt_tx.send(String::new());
                break Ok(ControlFlow::Continue(cmd));
            }
        }
    }
}
