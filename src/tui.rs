use crossterm::{
    event::{Event, EventStream, KeyCode},
    terminal,
};
use futures_util::StreamExt;
use ratatui::{
    DefaultTerminal,
    layout::Rect,
    text::Line,
    widgets::{Block, Padding, Paragraph, Wrap},
};

use crate::api::surah::Data;

pub async fn tui_run(terminal: &mut DefaultTerminal, data: Data) {
    let mut reader = EventStream::new();
    let mut exit = false;
    let mut scroll_y = 0;

    while !exit {
        terminal
            .draw(|frame| {
                let (cols, rows) = terminal::size().unwrap();
                let (width, height) = (80, 40);
                let (x, y) = (
                    cols.saturating_sub(width) / 2,
                    rows.saturating_sub(height) / 2,
                );

                let rect = Rect::new(x, y, width, height);
                let data = &data.ayat;

                let items: Vec<Line> = data
                    .iter()
                    .map(|f| Line::from(format!("{}. {}", f.nomor_ayat, f.teks_indonesia)))
                    .collect();

                let paragraph = Paragraph::new(items)
                    .block(Block::bordered().padding(Padding::new(1, 1, 1, 1)))
                    .wrap(Wrap { trim: true })
                    .scroll((scroll_y, 0));

                frame.render_widget(paragraph, rect);
            })
            .unwrap();

        tokio::select! {
            Some(Ok(event)) = reader.next() => {
                if let Event::Key(key) = event {
                    match key.code {
                        KeyCode::Char('q') | KeyCode::Esc => {
                            exit = true;
                        }
                        KeyCode::Down => {
                            scroll_y = scroll_y.saturating_add(1);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}
