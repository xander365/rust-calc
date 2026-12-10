use std::{env, process::ExitCode};

fn calculate(args: &[&str]) -> Result<f64, &'static str> {
    fn number(s: &str) -> Result<f64, &'static str> {
        match s {
            "pi" => Ok(std::f64::consts::PI),
            "e" => Ok(std::f64::consts::E),
            _ => s.parse::<f64>().ok().filter(|x| x.is_finite()).ok_or("expected a finite number, pi, or e"),
        }
    }
    let result = match args {
        [x] => number(x)?,
        [function, x] => {
            let x = number(x)?;
            match *function {
                "sin" => x.sin(), "cos" => x.cos(), "tan" => x.tan(),
                "sqrt" => x.sqrt(), "ln" => x.ln(), "log10" => x.log10(),
                "exp" => x.exp(), "abs" => x.abs(),
                _ => return Err("unknown function"),
            }
        }
        [x, op, y] => {
            let (x, y) = (number(x)?, number(y)?);
            match *op {
                "+" => x + y, "-" => x - y, "*" => x * y,
                "/" | "%" if y == 0.0 => return Err("division by zero"),
                "/" => x / y, "%" => x % y, "^" => x.powf(y),
                _ => return Err("unknown operator"),
            }
        }
        _ => return Err("expected a number, FUNCTION NUMBER, or NUMBER OP NUMBER"),
    };
    if result.is_finite() { Ok(result) } else { Err("result is outside the finite real-number range") }
}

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

#[cfg(test)]
mod tests {
    use super::calculate;

    #[test]
    fn arithmetic() {
        assert_eq!(calculate(&["2", "^", "3"]), Ok(8.0));
        assert_eq!(calculate(&["-4", "*", "3"]), Ok(-12.0));
    }

    #[test]
    fn scientific_functions() {
        assert_eq!(calculate(&["sqrt", "81"]), Ok(9.0));
        assert!((calculate(&["cos", "pi"]).unwrap() + 1.0).abs() < 1e-12);
    }

    #[test]
    fn invalid_inputs() {
        for args in [&["1", "/", "0"][..], &["ln", "0"][..], &["sqrt", "-1"][..], &["NaN"][..], &[][..]] {
            assert!(calculate(args).is_err());
        }
    }
}
