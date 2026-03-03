use crate::engine::Engine;

mod engine;
mod sample;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let to_open = std::env::args().nth(1).ok_or("No filename given.")?;
    let data = std::fs::read(to_open)?;

    let xm = xmparse::Xm::parse(&data)?;

    // let header = Header::from_reader(&mut f)?;

    println!("Loaded file {}", xm.name());

    let mut engine = Engine::from_xm(xm);

    engine.wait_for_completion();
    engine.close_device();

    Ok(())
}
