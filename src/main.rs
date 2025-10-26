use std::{fs, path::PathBuf};

use clap::Parser;
use json_parser::{Result, parse, tokenize};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    #[arg(short, long)]
    file: PathBuf,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let json_string = fs::read_to_string(args.file).expect("JSON file cannot be read");
    let tokens = tokenize(json_string)?;
    let tree = parse(&tokens)?;
    println!("{tree:#?}");
    Ok(())
}
