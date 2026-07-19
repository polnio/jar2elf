mod class;

use anyhow::{Context as _, Result};
use std::path::PathBuf;

fn main() -> Result<()> {
    let path = {
        let mut args = std::env::args();
        let exe = args.next().unwrap();
        let Some(path) = args.next() else {
            eprintln!("Usage: {} <class>", exe);
            std::process::exit(1);
        };
        PathBuf::from(path)
    };

    let file =
        std::fs::File::open(&path).with_context(|| format!("Failed to open {}", path.display()))?;
    let class =
        class::parse(file).with_context(|| format!("Failed to parse {}", path.display()))?;
    dbg!(class);
    Ok(())
}
