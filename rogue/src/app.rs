use ratatui::Frame;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, KeyCode};
use ratatui::layout::{Constraint, Layout};


#[derive(Default)]
pub struct App {
    state: i16,
    exit: bool,
}



impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        self.state = 0; // Default state
        while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        if let Some(key) = event::read()?.as_key_press_event() {
        self.handle_key(key.code);
        }
        }
        Ok(())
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
        // Draws the default screen if state equals 0.
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(4),
        ]).areas(frame.area());

        frame.render_widget(Block::bordered(), header);
        frame.render_widget(Block::bordered(), body);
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