use std::{
    env,
    fs::read_to_string,
    io::{Write, stdin, stdout},
    path::Path,
};

use loxlib::{self, Scanner};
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

        let mut s = Scanner::new(&input);
        let tokens = s.scan_tokens();

        println!("{tokens:?}");
        // println!("wot")
    }
}

fn run_source(source: &str) {
    let scanner = Scanner::new(&source);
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
