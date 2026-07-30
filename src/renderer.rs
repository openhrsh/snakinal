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
        terminal::enable_raw_mode();

        execute!(
            //macro
            stdout(),
            EnterAlternateScreen,
            cursor::Hide,
            Clear(ClearType::All)
        )?;

        Ok(())
    }

    pub fn draw(&mut self) -> Result<()> {
        execute!(stdout(), cursor::MoveTo(10, 10), Print("helloooo"))?;

        stdout().flush()?;

        Ok(())
    }

    pub fn terminate(&mut self) -> Result<()> {
        execute!(stdout(), cursor::Show, LeaveAlternateScreen)?;

        terminal::disable_raw_mode();

        Ok(())
    }
}
