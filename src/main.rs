use renderer::Renderer;
use std::io::Result;
mod renderer;
fn main() -> Result<()> {
    let mut renderer = Renderer::new();

    renderer.init()?;
    renderer.draw()?;
    std::thread::sleep(std::time::Duration::from_secs(5));
    renderer.terminate();

    Ok(())
}
