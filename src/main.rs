use crate::args::Args;
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use ratatui::Frame;

mod args;
mod game;
use game::Game;
mod render;

fn main() {
    let Args {
        width,
        height,
        mines,
        screensaver: _,
    } = args::Args::parse();

    let mut terminal = ratatui::init();

    // Enable mouse capture
    crossterm::execute!(std::io::stdout(), crossterm::event::EnableMouseCapture)
        .expect("Failed to enable mouse capture");

    let mut state = Game::new(width, height, mines);
    let mut game_over = false;

    loop {
        terminal
            .draw(|frame| draw(frame, &mut state, game_over))
            .expect("Failed to draw frame");

        match event::read().expect("Failed to read event") {
            Event::Key(key_event) => {
                // Quit on 'q' or 'Q' or Escape
                match key_event.code {
                    KeyCode::Char('q' | 'Q') | KeyCode::Esc => {
                        break;
                    }
                    _ => {}
                }
            }
            Event::Mouse(mouse_event) => {
                if game_over {
                    continue;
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
                            state.screen_to_pos(mouse_event.column, mouse_event.row, area)
                            && let Some(result) = state.reveal(pos)
                                && result.is_err() {
                                    game_over = true;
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
                            state.screen_to_pos(mouse_event.column, mouse_event.row, area)
                        {
                            state.flag(pos);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    // Disable mouse capture before exiting
    crossterm::execute!(std::io::stdout(), crossterm::event::DisableMouseCapture)
        .expect("Failed to disable mouse capture");

    ratatui::restore();
}

fn draw(frame: &mut Frame, state: &mut Game, game_over: bool) {
    state.render(frame);

    if game_over {
        use ratatui::layout::{Alignment, Rect};
        use ratatui::style::{Color, Modifier, Style};
        use ratatui::widgets::{Block, Borders, Clear, Paragraph};

        // Create a centered popup for game over message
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
            .style(Style::default().bg(Color::Black).fg(Color::Red));

        let game_over_text = Paragraph::new("GAME OVER!\n\nPress Q to quit")
            .style(Style::default().fg(Color::Red).add_modifier(Modifier::BOLD))
            .alignment(Alignment::Center)
            .block(block);

        frame.render_widget(game_over_text, popup_area);
    }
}
