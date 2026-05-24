use crate::{
    play::Play,
    prompt::{consent_live_prompt, prompt},
    run::Consent,
    ser::Deserialise,
    terminal::Txs,
};
use core::{mem::swap, ops::ControlFlow};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    net::TcpStream,
    select,
    sync::mpsc,
};
pub async fn consent_live_receive(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    log_tx: &mpsc::Sender<String>,
) -> Result<ControlFlow<(), Consent>, String> {
    let mut buf = [0; 2];
    loop {
        _ = log_tx.send("consent receiving...\n".into()).await;
        select![
            biased;
            result = prompt(stdin_rx) => {
                if result?.is_continue() {
                    _ = log_tx.send("\x1b[1;31merror\x1b[22;39m: redundant string\n".into()).await;
                    continue;
                }
                stream.write(&[0]).await.map_err(|err| err.to_string())?;
                break Ok(ControlFlow::Break(()));
            }
            result = receive(stream, &mut buf) => {
                let Some(consent) = Deserialise::from_bytes(&buf[..result?]).map_err(|err| format!["deserialising: {err}"])?.0 else {
                    _ = log_tx.send("broken\n".into()).await;
                    break Ok(ControlFlow::Break(()));
                };
                if consent == Consent::Accept {
                    _ = log_tx.send("\x1b[32maccepted\x1b[39m\n".into()).await;
                } else {
                    _ = log_tx.send("\x1b[31mdeclined\x1b[39m\n".into()).await;
                }
                break Ok(ControlFlow::Continue(consent));
            }
        ];
    }
}
pub async fn play_live_receive(
    stream: &mut TcpStream,
    stdin_rx: &mut mpsc::Receiver<String>,
    txs: &Txs,
) -> Result<ControlFlow<(), Play>, String> {
    let mut buf = [0; 1024];
    loop {
        _ = txs.log.send("play receiving...\n".into()).await;
        select![
            biased;
            result = prompt(stdin_rx) => {
                if result?.is_continue() {
                    _ = txs.log.send("\x1b[1;31merror\x1b[22;39m: redundant string\n".into()).await;
                    continue;
                }
                stream.write(&[0]).await.map_err(|err| err.to_string())?;
                break Ok(ControlFlow::Break(()));
            }
            result = receive(stream, &mut buf) => {
                let Some::<Play>(mut play) = Deserialise::from_bytes(&buf[..result?]).map_err(|err| format!["deserialising: {err}"])?.0 else {
                    _ = txs.log.send("broken\n".into()).await;
                    break Ok(ControlFlow::Break(()));
                };
                swap(&mut play.clocks.0, &mut play.clocks.1);
                play.tribe = !play.tribe;
                let mut writer = String::with_capacity(16);
                play.foe_clock_write(&mut writer);
                _ = txs.foe_clock.send(writer);
                let mut writer = String::with_capacity(1024);
                play.game_write(&mut writer);
                _ = txs.game.send(writer);
                let mut writer = String::with_capacity(16);
                play.your_clock_write(&mut writer);
                _ = txs.your_clock.send(writer);
                if consent_live_prompt(stream, stdin_rx, &txs.log, &txs.prompt).await? == ControlFlow::Continue(Consent::Accept) {
                    break Ok(ControlFlow::Continue(play));
                }
                _ = txs.foe_clock.send(String::new());
                _ = txs.game.send(String::new());
                _ = txs.your_clock.send(String::new());
            }
        ];
    }
}
pub async fn receive(stream: &mut TcpStream, buf: &mut [u8]) -> Result<usize, String> {
    let mut len_buf = [0; 4];
    stream
        .read_exact(&mut len_buf)
        .await
        .map_err(|err| err.to_string())?;
    let len = (u32::from_le_bytes(len_buf) as usize).min(buf.len());
    stream
        .read_exact(&mut buf[..len])
        .await
        .map_err(|err| err.to_string())
}
pub async fn transmit(stream: &mut TcpStream, bytes: &[u8]) -> Result<(), String> {
    let mut buf = (bytes.len() as u32).to_le_bytes().to_vec();
    buf.extend(bytes);
    stream.write_all(&buf).await.map_err(|err| err.to_string())
}
