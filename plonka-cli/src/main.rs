use chrono::{DateTime, Local, TimeDelta, Utc};
use color_eyre::Result;

use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind},
    layout::{Constraint, Direction, Layout, Rect},
    text::Line,
    widgets::{Block, Paragraph},
};
use std::collections::VecDeque;
use std::time::Duration;

fn main() -> Result<()> {
    color_eyre::install()?;
    let terminal = ratatui::init();
    let app_result = App::new().run(terminal);
    ratatui::restore();
    app_result
}
struct App {
    fixed_update: FixedUpdate,
    plonka_points: i32,
}

impl App {
    fn new() -> Self {
        Self {
            fixed_update: FixedUpdate::new(10),
            plonka_points: 0,
        }
    }

    fn run(mut self, mut terminal: DefaultTerminal) -> Result<()> {
        loop {
            let updated = self.fixed_update.update();

            if updated {
                terminal.draw(|frame| self.draw(frame))?;
            }
            let timeout =
                Duration::from_millis(self.fixed_update.delta_max.num_milliseconds() as u64);

            if event::poll(timeout)? {
                let evt = event::read()?;

                if let Event::Key(key) = evt
                    && key.kind == KeyEventKind::Press
                {
                    match key.code {
                        KeyCode::Left => {
                            self.plonka_points = self.plonka_points.saturating_sub(1);
                        }
                        KeyCode::Right => {
                            self.plonka_points = self.plonka_points.saturating_add(1);
                        }
                        KeyCode::Char('q') => return Ok(()),
                        _ => {}
                    }
                }
            }
        }
    }

    fn draw(&self, frame: &mut Frame) {
        let dt_date = Local::now().format("%Y-%m-%d %H:%M:%S");
        let fps = {
            self.fixed_update
                .get_average_frame_time()
                .num_milliseconds()
                .max(1)
                / 1000
        };

        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3),
                Constraint::Min(1),
                Constraint::Length(3),
            ])
            .split(frame.area());

        let config_dir = plonka_core::get_config_dir().unwrap().display().to_string();
        let data_dir = plonka_core::get_data_dir().unwrap().display().to_string();
        let content = vec![
            Line::from(format!("Config directory: {}", config_dir)),
            Line::from(format!("Data directory: {}", data_dir)),
            Line::from("Press 'q' to quit."),
            Line::from(format!(
                "Plonka Points: {}",
                if self.plonka_points > 0 {
                    format!("🦉 x {} !", self.plonka_points)
                } else {
                    "0".to_string()
                }
            )),
            Line::from(format!(
                "Plonka Points: {}",
                self.fixed_update
                    .get_average_frame_time()
                    .num_milliseconds()
            )),
        ];

        let paragraph = Paragraph::new(content)
            .block(
                Block::bordered()
                    .title(Line::from("plonka! 🦉").left_aligned())
                    .title(Line::from(format!("Current Date: {}", dt_date)).centered())
                    .title(Line::from(format!("fps: {}", fps)).right_aligned()),
            )
            .centered();
        // let content_paragraph = Paragraph::new(content)
        //     .block(Block::bordered().title("Directories"))
        //     .centered();
        // let footer_paragraph = Paragraph::new(footer)
        //     .block(Block::bordered().title("Footer"))
        //     .centered();

        frame.render_widget(paragraph, frame.area());
    }

    fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
        // Cut the given rectangle into three vertical pieces
        let popup_layout = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ])
            .split(r);

        // Then cut the middle vertical piece into three width-wise pieces
        Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ])
            .split(popup_layout[1])[1] // Return the middle chunk
    }
}

struct FixedUpdate {
    last_step: DateTime<Utc>,
    accumulated_delta: TimeDelta,
    delta_max: TimeDelta,
    frame_time: VecDeque<TimeDelta>,
}

impl FixedUpdate {
    fn new(step_rate: i64) -> Self {
        let mut frame_time = VecDeque::with_capacity(10);
        frame_time.resize(10, TimeDelta::zero());

        Self {
            last_step: Utc::now(),
            accumulated_delta: TimeDelta::zero(),
            delta_max: TimeDelta::milliseconds(1000 / step_rate),
            frame_time,
        }
    }

    fn update(&mut self) -> bool {
        let now = Utc::now();
        let dt = now - self.last_step;
        self.last_step = now;

        self.accumulated_delta += dt;

        if self.accumulated_delta >= self.delta_max {
            self.frame_time.pop_front();
            self.frame_time.push_back(self.accumulated_delta);
            self.accumulated_delta -= self.delta_max;
            return true;
        }
        false
    }

    fn get_average_frame_time(&self) -> TimeDelta {
        let total: TimeDelta = self.frame_time.iter().cloned().sum();
        total / (self.frame_time.len() as i32)
    }
}
