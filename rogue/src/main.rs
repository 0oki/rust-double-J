// use ratatui::crossterm::event;
mod app;
mod map;
mod entity;
mod dungeon;
<<<<<<< Updated upstream
=======
mod app_state;
//mod entity;
>>>>>>> Stashed changes

fn main() -> std::io::Result<()> {
    // Run TUI app
    /*ratatui::run(|terminal| {
        loop {
        // Draw text
        terminal.draw(test::draw_color)?;
        // Process event
        if event::read()?.is_key_press() {
        break Ok(());
    }
    }
    }) */

   ratatui::run(|terminal| app::App::new().run(terminal))
}


