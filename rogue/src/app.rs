use ratatui::Frame;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout};
use crate::entity::{Entity};
use crate::map::{generate_map};
use crate::dungeon::{DungeonLevel, LevelConfig};

pub struct App {
    state: i16,
    exit: bool,
    current_level: DungeonLevel,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        if let Some(key) = event::read()?.as_key_press_event() {
            self.handle_key(key.code);
        }
        }
        Ok(())
    }

    pub fn new() -> Self {

        let level = LevelConfig{
            sector_width: 12, 
            sector_height: 8,
            min_cols: 3,
            max_cols: 4,
            min_rows: 2,
            max_rows: 3,
            extra_count: 3,
        };

        let map = generate_map(&level);

        let dungeon = DungeonLevel{
            floor: 0,
            map: map,
        };

        Self {
            state: 0,
            exit: false,
            current_level: dungeon,
        }

    }

    fn draw(&mut self, frame: &mut Frame) {
        // Handles all draw functions
        if self.state == 0 {
            self.draw_default_screen(frame);
        }

        else {
            self.draw_test(frame);
        }
    }

    fn handle_key(&mut self, code: KeyCode) {
        match code {
            KeyCode::Char('x') => self.exit = true,
            KeyCode::Char('y') => {}, // Up
            KeyCode::Char('g') => {}, // Left
            KeyCode::Char('h') => {}, // Down
            KeyCode::Char('j') => {}, // Right
            KeyCode::Char('t') => {}, // Up-Left
            KeyCode::Char('u') => {}, // Up-Right
            KeyCode::Char('b') => {}, // Down-left
            KeyCode::Char('n') => {}, // Down-Right
            KeyCode::Char(',') => {}, // Pick up an object
            KeyCode::Char('d') => {}, // Drop an object
            KeyCode::Char('e') => {}, // Eat 
            KeyCode::Char('q') => {}, // Quaff a potion
            KeyCode::Char('r') => {}, // Read a scroll
            KeyCode::Char('w') => {}, // Wield a weapon
            KeyCode::Char('W') => {}, // Wear an armor
            KeyCode::Char('T') => {}, // Take off an armor
            KeyCode::Char('a') => {}, // Throw an arrow
            KeyCode::Char('P') => {}, // Put on a ring
            KeyCode::Char('R') => {}, // Remove a ring
            KeyCode::Char('z') => {}, // Zap a wand
            KeyCode::Char('s') => {}, // Search for traps nearby
            KeyCode::Char('>') => {}, // Go up
            KeyCode::Char('<') => {}, // Go down
            _ => {}
        }
    }

    fn draw_default_screen(&mut self, frame: &mut Frame) {

        let map_width = self.current_level.map.width() as u16 + 2;
        let map_height = self.current_level.map.height() as u16 + 2;

        // Draws the default screen if state equals 0.
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(4),
        ]).areas(frame.area());

        let [_vertical_space, map_area, _bottom_space] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(map_height),
            Constraint::Fill(1),
        ]).areas(body);

        let [_left_space, centered_map, _right_space] = Layout::horizontal([
            Constraint::Fill(1),
            Constraint::Length(map_width),
            Constraint::Fill(1),
        ]).areas(map_area);

        frame.render_widget(Block::bordered(), header);

        let paragraph = Paragraph::new(self.current_level.map.render_text())
            .block(Block::bordered().title("Map"));
        frame.render_widget(paragraph, centered_map);

        frame.render_widget(Block::bordered().title("Status. Press x to exit."), footer);
    }

    fn draw_test(&mut self, frame: &mut Frame) {
        // Test display
        let text = vec![
        Line::from(vec![
        Span::raw("Status: "),
        Span::styled("OK", Style::new().fg(Color::Green).bold()),
        ]),
        Line::from("A shorter way to style text. Press x to exit.".yellow().italic()),
        ];
        let paragraph = Paragraph::new(text)
        .block(Block::bordered().title("Report"))
        .wrap(Wrap { trim: true });
        frame.render_widget(paragraph, frame.area());
    }

}