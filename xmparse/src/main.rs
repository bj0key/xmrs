fn main() -> Result<(), Box<dyn std::error::Error>> {
    let to_open = std::env::args().nth(1).ok_or("No filename given.")?;
    let data = std::fs::read(to_open)?;

    let xm = xmparse::Xm::parse(&data)?;

    // let header = Header::from_reader(&mut f)?;

    println!("Header: {:#?}", xm.header);
    println!("{} instruments:", xm.insts.len());
    for (i, inst) in xm.insts.iter().enumerate() {
        println!("Instrument {:02}: {:#?}", i + 1, inst.header);
        for (j, sample) in inst.samples.iter().enumerate() {
            println!("Sample {:02}: {:#?}", j + 1, sample.header);
        }
    }
    Ok(())
}
