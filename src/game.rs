use crate::types::{Position};
use crate::input::Command;

pub struct Game {
    player_pos: Position,
}
impl Game {
    pub fn new() -> Self {
        Self {
            player_pos: Position {x: 20, y: 20},
        }
    }

    pub fn position(&self) -> &Position {
        &self.player_pos
    }

    pub fn handle_command(&mut self, command: Command) {
        match command {
            Command::Up => self.player_pos.y -= 10,
            Command::Down => self.player_pos.y += 10,
            Command::Left => self.player_pos.x -= 10,
            Command::Right => self.player_pos.x += 10,
            Command::Quit => {},
        }
    }
}