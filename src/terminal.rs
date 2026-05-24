use ansi_to_tui::IntoText;
use core::{mem::take, time::Duration};
use ratatui::{
    crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    prelude::*,
    widgets::{Block, Borders, Paragraph, Wrap},
};
use tokio::{
    select,
    sync::{mpsc, watch},
    task::yield_now,
};
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Areas {
    evolutions: Rect,
    foe_clock: Rect,
    game: Rect,
    log: Rect,
    stdin: Rect,
    your_clock: Rect,
}
impl Areas {
    fn new(frame: &Frame) -> Self {
        let rects = Layout::new(
            Direction::Horizontal,
            [
                Constraint::Fill(0),
                Constraint::Length(28),
                Constraint::Fill(0),
            ],
        )
        .split(
            Layout::new(
                Direction::Vertical,
                [Constraint::Length(17), Constraint::Fill(0)],
            )
            .split(frame.area())[0],
        );
        let middle_rects = Layout::new(
            Direction::Vertical,
            [
                Constraint::Length(2),
                Constraint::Length(10),
                Constraint::Length(1),
                Constraint::Length(4),
            ],
        )
        .split(rects[1]);
        Self {
            evolutions: rects[0],
            foe_clock: middle_rects[0],
            game: middle_rects[1],
            log: rects[2],
            stdin: middle_rects[3],
            your_clock: middle_rects[2],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Data {
    evolutions: String,
    foe_clock: String,
    game: String,
    log: String,
    prompt: String,
    stdin: String,
    your_clock: String,
}
impl Data {
    fn new() -> Self {
        Self {
            evolutions: String::new(),
            foe_clock: String::new(),
            game: String::new(),
            log: String::new(),
            prompt: String::new(),
            stdin: String::new(),
            your_clock: String::new(),
        }
    }
    async fn sync(&mut self, rxs: &mut Rxs) -> Result<(), String> {
        select![
            biased;
            option = rxs.evolutions.recv() => {
                self.evolutions += &option.ok_or("evolutions channel shutdown")?;
                let lines: Vec<_> = self.evolutions.split('\n').map(ToOwned::to_owned).collect();
                if lines.len() > 15 {
                    self.evolutions = lines[lines.len() - 15..].join("\n");
                }
            }
            option = rxs.log.recv() => {
                self.log += &option.ok_or("log channel shutdown")?;
                let lines: Vec<_> = self.log.split('\n').map(ToOwned::to_owned).collect();
                if lines.len() > 15 {
                    self.log = lines[lines.len() - 15..].join("\n");
                }
            }
            result = rxs.foe_clock.changed() => {
                result.map_err(|err| format!["foe clock channel: {err}"])?;
                self.foe_clock.clone_from(&rxs.foe_clock.borrow_and_update());
            }
            result = rxs.game.changed() => {
                result.map_err(|err| format!["game channel: {err}"])?;
                self.game.clone_from(&rxs.game.borrow_and_update());
            }
            result = rxs.prompt.changed() => {
                result.map_err(|err| format!["prompt channel: {err}"])?;
                self.prompt.clone_from(&rxs.prompt.borrow_and_update());
            }
            result = rxs.stdin.changed() => {
                result.map_err(|err| format!["standard input channel: {err}"])?;
                self.stdin.clone_from(&rxs.stdin.borrow_and_update());
            }
            result = rxs.your_clock.changed() => {
                result.map_err(|err| format!["Your clock channel: {err}"])?;
                self.your_clock.clone_from(&rxs.your_clock.borrow_and_update());
            }
        ];
        Ok(())
    }
}
#[derive(Debug)]
pub struct Rxs {
    pub evolutions: mpsc::Receiver<String>,
    pub foe_clock: watch::Receiver<String>,
    pub game: watch::Receiver<String>,
    pub log: mpsc::Receiver<String>,
    pub prompt: watch::Receiver<String>,
    pub stdin: watch::Receiver<String>,
    pub your_clock: watch::Receiver<String>,
}
#[derive(Clone, Debug)]
pub struct Txs {
    pub evolutions: mpsc::Sender<String>,
    pub foe_clock: watch::Sender<String>,
    pub game: watch::Sender<String>,
    pub log: mpsc::Sender<String>,
    pub prompt: watch::Sender<String>,
    pub stdin: watch::Sender<String>,
    pub your_clock: watch::Sender<String>,
}
pub fn channels_get() -> (Txs, Rxs) {
    let (evolutions_tx, evolutions_rx) = mpsc::channel::<String>(256);
    let (foe_clock_tx, foe_clock_rx) = watch::channel(String::default());
    let (game_tx, game_rx) = watch::channel(String::default());
    let (log_tx, log_rx) = mpsc::channel(256);
    let (prompt_tx, prompt_rx) = watch::channel(String::default());
    let (stdin_tx, stdin_rx) = watch::channel(String::default());
    let (your_clock_tx, your_clock_rx) = watch::channel(String::default());
    (
        Txs {
            evolutions: evolutions_tx,
            foe_clock: foe_clock_tx,
            game: game_tx,
            log: log_tx,
            prompt: prompt_tx,
            your_clock: your_clock_tx,
            stdin: stdin_tx,
        },
        Rxs {
            evolutions: evolutions_rx,
            foe_clock: foe_clock_rx,
            game: game_rx,
            log: log_rx,
            prompt: prompt_rx,
            your_clock: your_clock_rx,
            stdin: stdin_rx,
        },
    )
}
pub async fn events_handle(
    stdin_tx: &mpsc::Sender<String>,
    log_tx: &mpsc::Sender<String>,
    stdin_widget_tx: &watch::Sender<String>,
) -> Result<(), String> {
    let mut writer = String::with_capacity(512);
    loop {
        if event::poll(Duration::from_millis(50)).unwrap()
            && let Ok(Event::Key(event)) = event::read()
        {
            match event {
                KeyEvent {
                    code: KeyCode::Char('c'),
                    modifiers: KeyModifiers::CONTROL,
                    ..
                } => {
                    break Ok(());
                }
                KeyEvent {
                    code: KeyCode::Esc, ..
                } => _ = log_tx.send("\x1b[1;31merror\x1b[22;39m: escape attempted, do press\x1b[34m ^C\x1b[39m\n".into()).await,
                KeyEvent {
                    code: KeyCode::Char(char),
                    ..
                } => {
                    writer.push(char);
                    stdin_widget_tx.send(writer.clone()).map_err(|err| {
                        format!["standard input widget channel: {err}"]
                    })?;
                }
                KeyEvent {
                    code: KeyCode::Backspace,
                    ..
                } => {
                    writer.pop();
                    stdin_widget_tx.send(writer.clone()).map_err(|err| {
                        format!["standard input widget channel: {err}"]
                    })?;
                }
                KeyEvent {
                    code: KeyCode::Enter,
                    ..
                } => {
                    stdin_tx
                        .send(take(&mut writer))
                        .await
                        .map_err(|err| format!["standard input channel: {err}"])?;
                    stdin_widget_tx.send(Default::default()).map_err(|err| {
                        format!["standard input widget channel: {err}"]
                    })?;
                }
                _ => {}
            }
        } else {
            yield_now().await;
        }
    }
}
pub async fn handle(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    rxs: &mut Rxs,
) -> Result<(), String> {
    let mut data = Data::new();
    loop {
        _ = terminal.draw(|frame| render(frame, &data));
        data.sync(rxs).await?;
    }
}
fn render(frame: &mut Frame, data: &Data) {
    let areas = Areas::new(frame);
    frame.render_widget(
        Paragraph::new(&*data.evolutions)
            .block(Block::new().borders(Borders::ALL))
            .scroll((
                (data
                    .evolutions
                    .lines()
                    .map(|line| line.len() as u16 / areas.evolutions.width.saturating_sub(2) + 1)
                    .sum::<u16>())
                .saturating_sub(areas.evolutions.height.saturating_sub(2)),
                0,
            ))
            .wrap(Wrap { trim: false }),
        areas.evolutions,
    );
    frame.render_widget(
        Paragraph::new(&*data.foe_clock)
            .block(Block::new().borders(Borders::TOP))
            .centered(),
        areas.foe_clock,
    );
    frame.render_widget(
        Paragraph::new(data.game.into_text().unwrap_or_default()),
        areas.game,
    );
    let log = data.log.into_text().unwrap_or_default();
    let log_height: u16 = log
        .lines
        .iter()
        .map(|line| line.width() as u16 / areas.log.width.saturating_sub(2) + 1)
        .sum();
    frame.render_widget(
        Paragraph::new(log)
            .block(Block::new().borders(Borders::ALL))
            .scroll((
                log_height.saturating_sub(areas.log.height.saturating_sub(2)),
                0,
            ))
            .wrap(Wrap { trim: false }),
        areas.log,
    );
    let stdin_height = data.stdin.len() as u16 / areas.stdin.width + 1;
    frame.render_widget(
        Paragraph::new(&*data.stdin)
            .block(
                Block::new()
                    .borders(Borders::BOTTOM | Borders::TOP)
                    .title(&*data.prompt)
                    .title_style(Style::new().bold()),
            )
            .scroll((
                stdin_height.saturating_sub(areas.stdin.height.saturating_sub(2)),
                0,
            ))
            .wrap(Wrap { trim: false }),
        areas.stdin,
    );
    frame.render_widget(
        Paragraph::new(&*data.your_clock).centered(),
        areas.your_clock,
    );
}
