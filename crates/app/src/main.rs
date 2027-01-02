use std::io;

fn main() -> io::Result<()> {
    let os = std::fs::read("roms/ATARIXL.ROM")?;
    let basic = std::fs::read("roms/ATARIBAS.ROM")?;

    if std::env::args().any(|arg| arg == "--cli") {
        cli::run(os, basic)
    } else {
        gui::run(os, basic)
    }
}
