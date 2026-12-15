mod test;
use ratatui::crossterm::event;
fn main() -> std::io::Result<()> {
    // Run TUI app
    ratatui::run(|terminal| {
        loop {
        // Draw text
        terminal.draw(test::draw_color)?;
        // Process event
        if event::read()?.is_key_press() {
        break Ok(());
    }
    }
    })
}


