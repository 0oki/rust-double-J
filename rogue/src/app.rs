use ratatui::DefaultTerminal;
use ratatui::Frame;
use ratatui::widgets::{Block, Paragraph};
use ratatui::crossterm::event::{self, KeyCode};

#[derive(Default)]
pub struct App {
count: i64,
exit: bool,
}

impl App {

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> std::io::Result<()> {
        while !self.exit {
        terminal.draw(|frame| self.draw(frame))?;
        self.handle_events()?;
        }
        Ok(())
    }

    pub fn draw(&self, frame: &mut Frame) {
        let block = Block::bordered().title("Counter (Up/Down, q quits)");
        let text = Paragraph::new(format!("Count: {}", self.count))
        .centered()
        .block(block);
        frame.render_widget(text, frame.area());
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        if let Some(key) = event::read()?.as_key_press_event() {
        match key.code {
        KeyCode::Up => self.count += 1,
        KeyCode::Down => self.count -= 1,
        KeyCode::Char('q') => self.exit = true,
        _ => {}
        }
        }
        Ok(())
    }
}