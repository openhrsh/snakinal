use crate::game::Game;
use crossterm::{
    cursor, execute,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{Result, Write, stdout};

//?; is return error immediately if failed

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Self
    }

    pub fn init(&mut self) -> Result<()> {
        //Result<()> is basically Result<T>
        terminal::enable_raw_mode()?;

        execute!(
            //macro
            stdout(),
            EnterAlternateScreen,
            cursor::Hide,
            Clear(ClearType::All)
        )?;

        Ok(())
    }

    pub fn draw(&mut self, game: &Game) -> Result<()> {
        let pos = game.position();
        execute!(stdout(), cursor::MoveTo(pos.x, pos.y), Print("@"))?;

        stdout().flush()?;

        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        execute!(stdout(), Clear(ClearType::All))?;

        Ok(())
    }

    pub fn terminate(&mut self) -> Result<()> {
        execute!(stdout(), cursor::Show, LeaveAlternateScreen)?;

        terminal::disable_raw_mode()?;

        Ok(())
    }
}
