mod args;
mod class;
mod generate;
mod ir;
mod transpose;

use crate::args::Args;
use anyhow::{Context as _, Result};
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt as _;

fn main() -> Result<()> {
    let args = Args::parse();

    let input_file = std::fs::File::open(&args.path)
        .with_context(|| format!("Failed to open {}", args.path.display()))?;

    let class = class::parse(input_file)
        .with_context(|| format!("Failed to parse {}", args.path.display()))?;
    dbg!(&class);

    let ir = transpose::transpose(&class).context("Failed to transpose")?;
    dbg!(&ir);

    let bytes = generate::generate(&ir);

    let mut output_file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o755)
        .open(&args.output_path)
        .with_context(|| format!("Failed to create {}", args.output_path.display()))?;

    output_file
        .write_all(&bytes)
        .context("Failed to write to output file")?;

    Ok(())
}
