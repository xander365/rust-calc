//! Core calculator logic shared by the CLI and the HTTP server.

/// Evaluates `NUMBER`, `FUNCTION NUMBER`, or `NUMBER OP NUMBER`.
pub fn calculate(args: &[&str]) -> Result<f64, &'static str> {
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
