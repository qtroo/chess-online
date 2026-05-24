mod cfg;
mod game;
mod man;
mod net;
mod play;
mod prompt;
mod run;
mod ser;
mod terminal;
use ratatui::crossterm::ExecutableCommand as _;
static START_INSTANT: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
#[tokio::main]
async fn main() {
    START_INSTANT.set(std::time::Instant::now()).unwrap();
    crate::cfg::CFG
        .set(crate::cfg::Cfg::parse().await.unwrap_or_else(|err| {
            eprintln!["\x1b[1;31merror\x1b[22;39m: configuration: {err}"];
            Default::default()
        }))
        .unwrap();
    let (stdin_tx, mut stdin_rx) = tokio::sync::mpsc::channel(256);
    let (txs, mut rxs) = crate::terminal::channels_get();
    let mut terminal =
        ratatui::Terminal::new(ratatui::backend::CrosstermBackend::new(std::io::stdout()))
            .unwrap_or_else(|err| {
                eprintln!["\x1b[1;31mfatal error\x1b[22;39m: {err}"];
                std::process::exit(err.raw_os_error().unwrap_or(1));
            });
    _ = ratatui::crossterm::terminal::enable_raw_mode();
    _ = terminal
        .backend_mut()
        .execute(ratatui::crossterm::terminal::EnterAlternateScreen);
    tokio::select![
        biased;
        Err(err) = crate::terminal::handle(&mut terminal, &mut rxs) => {
            eprintln!["\x1b[1;31mfatal error\x1b[22;39m: {err}"];
            std::process::exit(1);
        }
        result = async {
            crate::run::run(&mut stdin_rx, &txs).await?;
            stdin_rx.recv().await;
            Ok::<_, String>(())
        } => {
            if let Err(err) = result {
                eprintln!["\x1b[1;31mfatal error\x1b[22;39m: {err}"];
                std::process::exit(1);
            }
        }
        result = {
            let log_tx = txs.log.clone();
            let stdin_widget_tx = txs.stdin.clone();
            async move { crate::terminal::events_handle(&stdin_tx, &log_tx, &stdin_widget_tx).await }
        } => {
            if let Err(err) = result {
                eprintln!["\x1b[1;31mfatal error\x1b[22;39m: {err}"];
                std::process::exit(1);
            }
        }
    ];
    _ = terminal
        .backend_mut()
        .execute(ratatui::crossterm::terminal::LeaveAlternateScreen);
    _ = ratatui::crossterm::terminal::disable_raw_mode();
}
