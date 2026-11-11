use std::{ops::ControlFlow, time::Duration};

use crate::{args::Args, solver::MineSolver};
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::{Frame, Terminal, backend::Backend, widgets::Paragraph};

mod args;
mod game;
use game::Game;
mod render;
mod solver;

struct AppState {
    mines: u16,
    game: Game,
    game_over: bool,
    solver: Option<MineSolver>,
}

impl AppState {
    fn new(width: u16, height: u16, mines: u16, screensaver: bool) -> Self {
        AppState {
            game: Game::new(width, height, mines),
            mines,
            solver: if screensaver {
                Some(MineSolver::new())
            } else {
                None
            },
            game_over: false,
        }
    }

    fn reset(&mut self) {
        self.game = Game::new(self.game.width(), self.game.height(), self.mines);
        self.game_over = false;
    }

    fn draw(&self, terminal: &mut Terminal<impl Backend>) {
        terminal
            .draw(|f| draw(f, self))
            .expect("Could not render frame");
    }

    fn solver_step(&mut self, delay: Duration) {
        if let Some(solver) = &mut self.solver {
            if self.game_over {
                return;
            }
            if let Some(mv) = solver.next_move(&self.game) {
                if let Some(go) = mv.apply(&mut self.game) {
                    self.game_over = go;
                }
            }
            std::thread::sleep(delay);
        }
    }

    fn read_event(&mut self, terminal: &Terminal<impl Backend>) -> ControlFlow<()> {
        match event::read().expect("Failed to read event") {
            Event::Key(key_event) => {
                if !key_event.is_press() {
                    return ControlFlow::Continue(());
                }
                // Quit on 'q' or 'Q' or Escape
                match key_event.code {
                    KeyCode::Char('q' | 'Q') | KeyCode::Esc => {
                        return ControlFlow::Break(());
                    }
                    KeyCode::Char('s' | 'S') => {
                        if self.solver.is_some() {
                            self.solver = None;
                        } else {
                            self.solver = Some(MineSolver::new());
                        }
                    }
                    KeyCode::Char('r' | 'R') => {
                        self.reset();
                    }
                    _ => {}
                }
            }
            Event::Mouse(mouse_event) => {
                if self.game_over {
                    return ControlFlow::Continue(());
                }

                match mouse_event.kind {
                    MouseEventKind::Down(MouseButton::Left) => {
                        // Get the terminal size to calculate position
                        let size = terminal.size().expect("Failed to get terminal size");
                        let area = ratatui::layout::Rect {
                            x: 0,
                            y: 0,
                            width: size.width,
                            height: size.height,
                        };

                        if let Some(pos) =
                            self.game
                                .screen_to_pos(mouse_event.column, mouse_event.row, area)
                            && let Some(result) = self.game.reveal(pos)
                            && result.is_err()
                        {
                            self.game_over = true;
                        }
                    }
                    MouseEventKind::Down(MouseButton::Right) => {
                        // Get the terminal size to calculate position
                        let size = terminal.size().expect("Failed to get terminal size");
                        let area = ratatui::layout::Rect {
                            x: 0,
                            y: 0,
                            width: size.width,
                            height: size.height,
                        };

                        if let Some(pos) =
                            self.game
                                .screen_to_pos(mouse_event.column, mouse_event.row, area)
                        {
                            self.game.flag(pos);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        ControlFlow::Continue(())
    }
}

fn main() {
    let Args {
        width,
        height,
        mines,
        screensaver,
        delay,
        reset_delay,
    } = args::Args::parse();

    let mut terminal = ratatui::init();
    // Enable mouse capture
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)
        .expect("Failed to enable mouse capture");

    let mut state = AppState::new(width, height, mines, screensaver);
    let mut won_time = None;

    loop {
        state.draw(&mut terminal);
        if event::poll(Duration::from_millis(25)).expect("Failed to read event")
            && let ControlFlow::Break(()) = state.read_event(&terminal)
        {
            break;
        }
        if state.game.winning() && won_time.is_none() {
            won_time = Some(std::time::Instant::now());
        }
        if let Some(won_at) = won_time
            && state.solver.is_some()
        {
            if std::time::Instant::now() - won_at > reset_delay {
                state.reset();
                won_time = None;
            }
        }
        state.solver_step(delay);
    }

    // Disable mouse capture before exiting
    crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)
        .expect("Failed to disable mouse capture");

    ratatui::restore();
}

fn popover(frame: &mut Frame, text: &str) {
    use ratatui::layout::{Alignment, Rect};
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::widgets::{Block, Borders, Clear, Paragraph};

    // Create a centered popup
    let area = frame.area();
    let popup_width = 30;
    let popup_height = 5;

    let popup_area = Rect {
        x: (area.width.saturating_sub(popup_width)) / 2,
        y: (area.height.saturating_sub(popup_height)) / 2,
        width: popup_width,
        height: popup_height,
    };

    // Clear the area and render the popup
    frame.render_widget(Clear, popup_area);

    let block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().bg(Color::Black).fg(Color::White));

    let paragraph = Paragraph::new(text)
        .style(
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .alignment(Alignment::Center)
        .block(block);

    frame.render_widget(paragraph, popup_area);
}

fn draw(frame: &mut Frame, state: &AppState) {
    use ratatui::layout::{Alignment, Rect};
    use ratatui::style::{Color, Modifier, Style};
    use ratatui::text::{Line, Span};
    state.game.render(frame);
    let area = frame.area();

    // Render instructions at the bottom
    let solver_instruction = if state.solver.is_some() {
        Span::styled(
            "S: Toggle Solver",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("S: Toggle Solver")
    };
    let instructions = Paragraph::new(Line::from(vec![
        Span::raw("Left Click: Reveal | Right Click: Flag | Q: Quit | "),
        solver_instruction,
        Span::raw(" | R: Reset"),
    ]))
    .style(Style::default().fg(Color::White))
    .alignment(Alignment::Center);

    let instruction_area = Rect {
        x: 0,
        y: area.height.saturating_sub(1),
        width: area.width,
        height: 1,
    };
    frame.render_widget(instructions, instruction_area);

    if state.game_over {
        popover(frame, "GAME OVER!\n\nPress Q to quit or R to restart");
    }

    if state.game.winning() {
        popover(frame, "YOU WON!\n\nPress Q to quit or R to restart");
    }
}
