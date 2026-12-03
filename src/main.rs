use advent_of_code_2026::{AdventOfCode, Part};
use clap::Parser;

#[derive(clap::Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    day: usize,

    #[arg(short, long)]
    part: Part,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let advent_of_code = AdventOfCode::new();

    let result = advent_of_code.calculate(args.day, args.part)?;

    println!("day {} part {:?}: result = {result}", args.day, args.part);

    Ok(())
}
