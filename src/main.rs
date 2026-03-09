use std::{
    env,
    fs::read_to_string,
    io::{Write, stdin, stdout},
    path::Path,
};

use loxlib::{evaluate_expression, expression_to_string};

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

        println!("{tokens:?}");

        let ast = loxlib::parse_tokens(&tokens);

        println!("{ast:?}");

        if let (Some(a), errors) = ast {
            errors.iter().for_each(|e| {
                println!("{e}");
            });
            println!("{}", expression_to_string(&a));

            match evaluate_expression(&a) {
                Ok(e) => println!("{e}"),
                Err(e) => println!("{e:?}"),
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
