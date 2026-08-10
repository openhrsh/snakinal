use crossterm::event::{self, Event, KeyEvent, KeyCode, KeyModifiers};

pub enum Command {
    Up,
    Down,
    Left,
    Right,
    Quit,
}

pub struct Input;

impl Input {
    
    pub fn parse_key(key: KeyCode) -> Option<Command> {
        match key {
            KeyCode::Up | KeyCode::Char('w') => Some(Command::Up),
            KeyCode::Down | KeyCode::Char('s') => Some(Command::Down),
            KeyCode::Left | KeyCode::Char('a') => Some(Command::Left),
            KeyCode::Right | KeyCode::Char('d') => Some(Command::Right),
            KeyCode::Char('q') => Some(Command::Quit),
            _ => None,
        }
    }

    pub fn read(&mut self) -> std::io::Result<Option<Command>> {
        if event::poll(std::time::Duration::from_millis(0))? {
            let event = event::read()?;

            if let Event::Key(key_event) = event {
                return Ok(Self::parse_key(key_event.code));
            }
        }

        Ok(None)
    }
}