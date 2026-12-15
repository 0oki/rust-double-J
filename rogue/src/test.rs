
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Paragraph, Wrap};

pub fn _draw(frame: &mut Frame) {
    
    let [header, body, footer] = Layout::vertical([
    Constraint::Length(3),
    Constraint::Fill(1),
    Constraint::Length(1),
    ]).areas(frame.area());

    let [sidebar, main] =
    Layout::horizontal([Constraint::Percentage(30),
    Constraint::Fill(1)]).areas(body);

    frame.render_widget(Block::bordered().title("Header"), header);
    frame.render_widget(Block::bordered().title("Sidebar"), sidebar);
    frame.render_widget(Block::bordered().title("Main"), main);

    frame.render_widget("Press any key to quit", footer);
}

pub fn _draw_color(frame: &mut Frame) {
    let text = vec![
    Line::from(vec![
    Span::raw("Status: "),
    Span::styled("OK", Style::new().fg(Color::Green).bold()),
    ]),
    Line::from("A shorter way to style text".yellow().italic()),
    ];
    let paragraph = Paragraph::new(text)
    .block(Block::bordered().title("Report"))
    .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, frame.area());
}
