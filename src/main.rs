use std::{
    env,
    fs::read_to_string,
    io::{Write, stdin, stdout},
    path::Path,
};

use loxlib::{evaluate_expression, expression_to_string, program_to_string, run_program};

fn main() {
    let first_arg = env::args().nth(1); //0 is likely the binary location
    match first_arg {
        Some(path) => run_file_at_path(path),
        None => run_repl(),
    }
}

fn run_repl() {
    loop {
        print!("> ");
        stdout().flush().unwrap();
        let input = read_user_input();

        if input.is_empty() {
            break;
        }

        let tokens = loxlib::scan_tokens(&input);

        // println!("{tokens:?}");

        let (expression, errors) = loxlib::parse_program(&tokens);

        if !errors.is_empty() {
            println!("Parsing errors:");
            errors.iter().for_each(|e| println!("{e}"));
        }

        if let Some(a) = expression {
            println!("{}", program_to_string(&a));

            match run_program(&a) {
                Ok(()) => println!("Done"),
                Err(e) => println!("Runtime error:{e:?}"),
            }
        }
    }
}

fn run_source(source: &str) {
    // let scanner = Scanner::new(&source);
}

fn run_file_at_path<T: AsRef<Path>>(path: T) {
    let contents = read_to_string(path).unwrap();
    run_source(&contents);
}

fn read_user_input() -> String {
    let mut out = String::new();
    stdin().read_line(&mut out).unwrap();
    out.trim().to_string()
}
