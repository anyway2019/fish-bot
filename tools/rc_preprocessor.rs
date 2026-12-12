use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    let arguments = env::args().skip(1).collect::<Vec<_>>();
    let input = arguments
        .iter()
        .find(|argument| argument.ends_with(".rc") && Path::new(argument).is_file())
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "RC input not found"))?;
    let bytes = fs::read(input)?;
    if let Some(position) = arguments.iter().position(|argument| argument == "-o") {
        if let Some(output) = arguments.get(position + 1) {
            fs::write(output, bytes)?;
            return Ok(());
        }
    }
    io::stdout().write_all(&bytes)
}
