mod args;
mod class;

use crate::args::Args;
use anyhow::{Context as _, Result};

fn main() -> Result<()> {
    let args = Args::parse();

    let file = std::fs::File::open(&args.path)
        .with_context(|| format!("Failed to open {}", args.path.display()))?;
    let class =
        class::parse(file).with_context(|| format!("Failed to parse {}", args.path.display()))?;
    dbg!(&class);

    Ok(())
}
