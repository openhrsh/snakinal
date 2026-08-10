use renderer::Renderer;
use std::io::Result;
use game::Game;
use input::Input;
use input::Command;

mod renderer;
mod game;
mod types;
mod input;


fn main() -> Result<()> {
    let mut renderer = Renderer::new();
    let mut game = Game::new();
    let mut input = Input;

    renderer.init()?;
    loop {
        if let Some(command) = input.read()? {
            match command {
                Command::Quit => break,
                _ => { game.handle_command(command); renderer.draw(&game)?; },
            }
        }
    }
    std::thread::sleep(std::time::Duration::from_secs(5));
    renderer.terminate().expect("Cannot terminate!");

    Ok(())
}
