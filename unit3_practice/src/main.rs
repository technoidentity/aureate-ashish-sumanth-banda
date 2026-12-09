use std::{env, fs, process};
use unit3_practice::{format_scores, passing_from_text};

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        return Err("Usage: unit3_practice <pass_mark> <file>".into());
    }

    let pass_mark = args[1]
        .parse::<i32>()
        .map_err(|_| "Pass mark must be an integer".to_string())?;
    let text = fs::read_to_string(&args[2])
        .map_err(|error| format!("Could not read {}: {error}", args[2]))?;
    let passed = passing_from_text(&text, pass_mark)?;

    println!("{}", format_scores(&passed));
    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        process::exit(1);
    }
}
