use std::io::{self, BufRead, Write};

use calculator_rust::calc::{format_result, AngleMode, Calculator, Value};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "rad".to_string());
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let mut calc = Calculator::new();
        calc.angle_mode = if mode == "deg" { AngleMode::Deg } else { AngleMode::Rad };
        match calc.evaluate(&line) {
            Ok(v) => {
                let kind = match v { Value::Int(_) => "int", Value::Float(_) => "float" };
                let _ = writeln!(out, "OK\t{}\t{}", kind, format_result(&v));
            }
            Err(e) => { let _ = writeln!(out, "ERR\t{}", e); }
        }
    }
}