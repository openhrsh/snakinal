use game::Game;
use input::Command;
use input::Input;
use renderer::Renderer;
use std::io::Result;

mod game;
mod input;
mod renderer;
mod types;

fn main() -> Result<()> {
    let mut renderer = Renderer::new();
    let mut game = Game::new();
    let mut input = Input;

    renderer.init()?;
    loop {
        if let Some(command) = input.read()? {
            match command {
                Command::Quit => break,
                _ => game.handle_command(command),
            }
        }
        renderer.clear()?;
        renderer.draw(&game)?;
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    std::thread::sleep(std::time::Duration::from_secs(0));
    renderer.terminate()?;

    Ok(())
}
