use rust_calc::calculate;
use std::{env, process::ExitCode};

const USAGE: &str = "Usage: rust-calc NUMBER | FUNCTION NUMBER | NUMBER OP NUMBER
Functions: sin cos tan (radians), sqrt ln log10 exp abs
Operators: + - * / % ^ (quote shell metacharacters)
Constants: pi e";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if matches!(args.as_slice(), ["--help"] | ["-h"]) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match calculate(&args) {
        Ok(value) => { println!("{value}"); ExitCode::SUCCESS }
        Err(error) => { eprintln!("Error: {error}
{USAGE}"); ExitCode::from(2) }
    }
}
