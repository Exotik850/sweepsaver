use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::game::{Game, Pos, Tile};

impl Game {
    pub fn render(&self, f: &mut Frame) {
        // Create a centered layout for the game board
        let area = f.area();

        // Calculate the game board size (2 chars wide per tile, 1 char tall per tile)
        let game_width = self.width() * 2;
        let game_height = self.height();

        // Center the game board
        let vertical_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length((area.height.saturating_sub(game_height)) / 2),
                Constraint::Length(game_height),
                Constraint::Min(0),
            ])
            .split(area);

        let horizontal_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Length((area.width.saturating_sub(game_width)) / 2),
                Constraint::Length(game_width),
                Constraint::Min(0),
            ])
            .split(vertical_chunks[1]);

        let game_area = horizontal_chunks[1];

        // Render each tile relative to the game area
        for y in 0..self.height() {
            for x in 0..self.width() {
                let pos = Pos::new(x, y);
                if let Some(tile) = self.get_tile(pos) {
                    // Create a frame that's offset by the game area position
                    let tile_area = Rect {
                        x: game_area.x + x * 2,
                        y: game_area.y + y,
                        width: 2,
                        height: 1,
                    };

                    let (symbol, style) = match tile {
                        Tile::Hidden(_) => {
                            ("■", Style::default().fg(Color::DarkGray).bg(Color::Black))
                        }
                        Tile::Flag(_) => (
                            "⚑",
                            Style::default()
                                .fg(Color::Red)
                                .bg(Color::Black)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Tile::HitMine => (
                            "✸",
                            Style::default()
                                .fg(Color::Red)
                                .bg(Color::DarkGray)
                                .add_modifier(Modifier::BOLD),
                        ),
                        Tile::Revealed(count) => {
                            let (symbol, color) = match count {
                                0 => (" ", Color::Gray),
                                1 => ("1", Color::Blue),
                                2 => ("2", Color::Green),
                                3 => ("3", Color::Red),
                                4 => ("4", Color::Magenta),
                                5 => ("5", Color::Yellow),
                                6 => ("6", Color::Cyan),
                                7 => ("7", Color::White),
                                _ => ("8", Color::LightRed),
                            };
                            (
                                symbol,
                                Style::default()
                                    .fg(color)
                                    .bg(Color::DarkGray)
                                    .add_modifier(Modifier::BOLD),
                            )
                        }
                    };

                    let text = Span::styled(symbol, style);
                    let paragraph = Paragraph::new(Line::from(vec![text]));
                    f.render_widget(paragraph, tile_area);
                }
            }
        }

        // Render instructions at the bottom
        let instructions = Paragraph::new("Left Click: Reveal | Right Click: Flag | Q: Quit")
            .style(Style::default().fg(Color::White))
            .alignment(Alignment::Center);

        let instruction_area = Rect {
            x: 0,
            y: area.height.saturating_sub(1),
            width: area.width,
            height: 1,
        };
        f.render_widget(instructions, instruction_area);
    }

    /// Convert screen coordinates to game position
    /// Returns None if the click is outside the game board
    pub fn screen_to_pos(&self, screen_x: u16, screen_y: u16, frame_area: Rect) -> Option<Pos> {
        let game_width = self.width() * 2;
        let game_height = self.height();

        // Calculate the game board offset (centered)
        let offset_x = (frame_area.width.saturating_sub(game_width)) / 2;
        let offset_y = (frame_area.height.saturating_sub(game_height)) / 2;

        // Check if click is within game bounds
        if screen_x < offset_x || screen_y < offset_y {
            return None;
        }

        let relative_x = screen_x - offset_x;
        let relative_y = screen_y - offset_y;

        // Convert to tile position (each tile is 2 chars wide, 1 char tall)
        let tile_x = relative_x / 2;
        let tile_y = relative_y;

        if tile_x < self.width() && tile_y < self.height() {
            Some(Pos::new(tile_x, tile_y))
        } else {
            None
        }
    }
}
