mod lexer;
mod parser;
mod eval;
mod units;

use std::{collections::HashMap, env, process::exit};
use parser::Parser;
use lexer::Lexer;
use eval::eval;
use units::Quantity;
use rust_decimal::prelude::*;
use rustyline::{Editor, history::DefaultHistory, error::ReadlineError};
use rand::Rng;

type FnPtr = fn(&[Decimal]) -> Result<Decimal,String>;

fn decimal_to_f64(d: Decimal) -> f64 { d.to_f64().unwrap() }
fn f64_to_decimal(f: f64) -> Decimal { Decimal::from_f64(f).unwrap() }

pub fn default_functions() -> HashMap<String, FnPtr> {
    let mut f: HashMap<String, FnPtr> = HashMap::new();

    // Trigonometrie
    f.insert("sin".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).sin())) } else { Err("sin expects 1 arg".into()) });
    f.insert("cos".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).cos())) } else { Err("cos expects 1 arg".into()) });
    f.insert("tan".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).tan())) } else { Err("tan expects 1 arg".into()) });
    f.insert("asin".into(), |args| {
        if args.len() != 1 { return Err("asin expects 1 arg".into()); }
        let x = decimal_to_f64(args[0]);
        if !(-1.0..=1.0).contains(&x) { return Err("asin domain error: input must be in [-1,1]".into()); }
        Ok(f64_to_decimal(x.asin()))
    });
    f.insert("acos".into(), |args| {
        if args.len() != 1 { return Err("acos expects 1 arg".into()); }
        let x = decimal_to_f64(args[0]);
        if !(-1.0..=1.0).contains(&x) { return Err("acos domain error: input must be in [-1,1]".into()); }
        Ok(f64_to_decimal(x.acos()))
    });
    f.insert("atan".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).atan())) } else { Err("atan expects 1 arg".into()) });

    // Wurzeln / Potenzen via f64
    f.insert("sqrt".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).sqrt())) } else { Err("sqrt expects 1 arg".into()) });
    f.insert("rt".into(), |args| if args.len()==2 { Ok(f64_to_decimal(decimal_to_f64(args[0]).powf(1.0 / decimal_to_f64(args[1])))) } else { Err("rt expects 2 args".into()) });
    f.insert("pow".into(), |args| if args.len()==2 { Ok(f64_to_decimal(decimal_to_f64(args[0]).powf(decimal_to_f64(args[1])))) } else { Err("pow expects 2 args".into()) });

    // Logarithmen / Exp
    f.insert("ln".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).ln())) } else { Err("ln expects 1 arg".into()) });
    f.insert("log10".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).log10())) } else { Err("log10 expects 1 arg".into()) });
    f.insert("logn".into(), |args| if args.len()==2 { Ok(f64_to_decimal(decimal_to_f64(args[0]).log(decimal_to_f64(args[1])))) } else { Err("logn expects 2 args".into()) });
    f.insert("exp".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]).exp())) } else { Err("exp expects 1 arg".into()) });

    // Min / Max
    f.insert("max".into(), |args| if !args.is_empty() { Ok(args.iter().cloned().max().unwrap()) } else { Err("max expects >=1 arg".into()) });
    f.insert("min".into(), |args| if !args.is_empty() { Ok(args.iter().cloned().min().unwrap()) } else { Err("min expects >=1 arg".into()) });

    // Rundung
    f.insert("abs".into(), |args| if args.len()==1 { Ok(args[0].abs()) } else { Err("abs expects 1 arg".into()) });
    f.insert("round".into(), |args| if args.len()==1 { Ok(args[0].round()) } else { Err("round expects 1 arg".into()) });
    f.insert("roundn".into(), |args| if args.len()==2 { 
        Ok(args[0].round_dp(args[1].to_u32().unwrap()))
    } else { Err("roundn expects 2 args".into()) });
    f.insert("floor".into(), |args| if args.len()==1 { Ok(args[0].floor()) } else { Err("floor expects 1 arg".into()) });
    f.insert("floorn".into(), |args| if args.len()==2 { Ok(args[0].round_dp_with_strategy(args[1].to_u32().unwrap(), RoundingStrategy::ToNegativeInfinity)) } else { Err("floorn expects 2 args".into()) });
    f.insert("ceil".into(), |args| if args.len()==1 { Ok(args[0].ceil()) } else { Err("ceil expects 1 arg".into()) });
    f.insert("ceiln".into(), |args| if args.len()==2 { Ok(args[0].round_dp_with_strategy(args[1].to_u32().unwrap(), RoundingStrategy::ToPositiveInfinity)) } else { Err("ceiln expects 2 args".into()) });

    // Zufall
    f.insert("rand".into(), |args| if args.is_empty() { Ok(f64_to_decimal(rand::rng().random::<f64>())) } else { Err("rand expects 0 args".into()) });
    f.insert("randsec".into(), |args| if args.len()==2 { 
        let min = args[0].to_i64().unwrap();
        let max = args[1].to_i64().unwrap();
        if min >= max { return Err("randsec: min >= max".into()); }
        Ok(f64_to_decimal(rand::rng().random_range(min..max) as f64))
    } else { Err("randsec expects 2 args".into()) });
    f.insert("randint".into(), |args| if args.len()==1 { 
        let max = args[0].to_i64().unwrap();
        Ok(f64_to_decimal(rand::rng().random_range(0..max) as f64))
    } else { Err("randint expects 1 arg".into()) });

    // Konstanten
    f.insert("pi".into(), |args| if args.is_empty() { Ok(f64_to_decimal(std::f64::consts::PI)) } else { Err("pi expects 0 args".into()) });
    f.insert("e".into(), |args| if args.is_empty() { Ok(f64_to_decimal(std::f64::consts::E)) } else { Err("e expects 0 args".into()) });
    f.insert("tau".into(), |args| if args.is_empty() { Ok(f64_to_decimal(std::f64::consts::TAU)) } else { Err("tau expects 0 args".into()) });

    // Grad <-> Radiant
    f.insert("deg2rad".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]) * std::f64::consts::PI / 180.0)) } else { Err("deg2rad expects 1 arg".into()) });
    f.insert("rad2deg".into(), |args| if args.len()==1 { Ok(f64_to_decimal(decimal_to_f64(args[0]) * 180.0 / std::f64::consts::PI)) } else { Err("rad2deg expects 1 arg".into()) });

    f
}

fn repl() {
    let mut vars: HashMap<String, Quantity> = HashMap::new();
    let funcs = default_functions();
    let mut rl: Editor<(), DefaultHistory> = Editor::new().unwrap();

    println!("Rust Calculator (Decimal) — Type 'exit', 'quit', 'q' or 'c' to exit.");

    loop {
        let line_trim = match rl.readline("> ") {
            Ok(l) => l.trim().to_string(),
            Err(ReadlineError::Interrupted) | Err(ReadlineError::Eof) => break,
            Err(e) => { println!("Error: {:?}", e); break; }
        };

        if line_trim.is_empty() || line_trim.starts_with('#') { continue; }

        let line_lower = line_trim.to_lowercase();

        // Exit commands
        if ["exit", "quit", "q", "c"].contains(&line_lower.as_str()) { break; }

        // Add to history
        let _ = rl.add_history_entry(&line_trim);

        match line_lower.as_str() {
            "vars" => {
                if vars.is_empty() { println!("No variables defined."); }
                else {
                    println!("Variables:");
                    for (k, v) in &vars {
                        if v.unit.is_dimensionless() {
                            println!("  {} = {}", k, v.value.normalize());
                        } else {
                            println!("  {} = {}[{}]", k, v.value.normalize(), v.unit.name);
                        }
                    }
                }
                continue;
            }
            "funcs" => {
                println!("Functions:");
                for k in funcs.keys() { println!("  {}", k); }
                continue;
            }
            "clear" => {
                vars.clear();
                println!("Cleared all variables.");
                continue;
            }
            "help" | "?" => {
                println!("Available commands:");
                println!("  vars       - List all defined variables");
                println!("  funcs      - List all available functions");
                println!("  units      - List all defined units");
                println!("  units <d>  - List all units of dimension <d> (e.g., length, volume, time)");
                println!("  clear      - Clear all defined variables");
                println!("  help | ?   - Show this help message");
                println!("  exit, quit, q, c - Exit the calculator");
                println!("You can enter mathematical expressions, assignments (e.g., x = 5), and use units (e.g., 10[cm]).");
                continue;
            }
            _ if line_lower.starts_with("units") => {
                let parts: Vec<&str> = line_trim.split_whitespace().collect();
                let units = units::unit_definitions();
                if parts.len() == 1 {
                    println!("Defined units:");
                    for (name, unit) in &units {
                        println!("  {} (dimension: {})", name, unit.dimension);
                    }
                } else {
                    let dim = parts[1].to_lowercase();
                    let filtered: Vec<_> = units.iter().filter(|(_, u)| u.dimension.to_lowercase() == dim).collect();
                    if filtered.is_empty() {
                        println!("No units found for dimension '{}'.", dim);
                    } else {
                        println!("Units for dimension '{}':", dim);
                        for (name, _) in filtered {
                            println!("  {}", name);
                        }
                    }
                }
                continue;
            }
            _ => {}
        }

        // Fallback: expression evaluation
        let lexer = Lexer::new(&line_trim);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);

        match parser.parse() {
            Ok(ast) => match eval(&ast, &mut vars, &funcs) {
                Ok(q) => {
                    if q.unit.is_dimensionless() {
                        println!("{}", q.value.normalize());
                    } else {
                        println!("{}[{}]", q.value.normalize(), q.unit.name);
                    }
                }
                Err(e) => println!("Eval error: {}", e),
            },
            Err(e) => println!("Parse error: {}", e),
        }
    }
}

fn print_help() {
    println!("Usage:");
    println!("  rscalc                    # Start interactive REPL");
    println!("  rscalc -h | --help        # Show this help message");
    println!("  rscalc -x | --expr <expr> # Evaluate expression(s), use semicolons to separate");
}

// Funktion um mehrere Ausdrücke mit Semikolons zu parsen und auszuführen
fn execute_multiple(input: &str) {
    let mut vars: std::collections::HashMap<String, Quantity> = std::collections::HashMap::new();
    let funcs = default_functions();

    for expr in input.split(';') {
        let expr = expr.trim();
        if expr.is_empty() { continue; }

        let lexer = Lexer::new(expr);
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);

        match parser.parse() {
            Ok(ast) => match eval(&ast, &mut vars, &funcs) {
                Ok(q) => {
                    if q.unit.is_dimensionless() {
                        println!("{}", q.value.normalize());
                    } else {
                        println!("{}[{}]", q.value.normalize(), q.unit.name);
                    }
                }
                Err(e) => eprintln!("Eval error in '{}': {}", expr, e),
            },
            Err(e) => eprintln!("Parse error in '{}': {}", expr, e),
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 {
        // Kein Argument → REPL starten
        repl();
    } else if args.len() >= 3 && args[1] == "-x" || args[1] == "--expr" {
        // Direktausführung
        let input = args[2..].join(" "); // alles nach -x zusammenfügen
        execute_multiple(&input);
    } else if args.len() == 2 && (args[1] == "-h" || args[1] == "--help") {
        print_help();
    } else {
        exit(0)
    }
}