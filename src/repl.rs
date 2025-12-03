use crate::ast::Node;
use crate::lexer::Lexer;
use crate::parser::Parser;
use std::io::{Stdin, Stdout, Write};

pub fn start(stdin: Stdin, mut stdout: Stdout) {
    loop {
        write!(stdout, ">> ").expect("Failed to write to stdout");
        stdout.flush().expect("Failed to flush stdout");

        let mut buffer = String::new();
        if let Err(e) = stdin.read_line(&mut buffer) {
            write!(stdout, "Error: {e}").expect("Failed to write to stdout");
            return;
        }

        if buffer == "\n" {
            break;
        }

        let lexer: Lexer = Lexer::new(&buffer);
        let mut parser = Parser::new(lexer).expect("Failed to create parser");
        let program = parser.parse().expect("Failed to parse program");

        write!(stdout, "{:?}\n", program.to_string()).expect("Failed to write to stdout");
    }
}
