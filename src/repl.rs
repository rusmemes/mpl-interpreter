use crate::evaluator::Evaluator;
use crate::lexer::Lexer;
use crate::parser::Parser;
use std::io::{Stdin, Stdout, Write};

pub fn start(stdin: Stdin, mut stdout: Stdout) {
    let evaluator = Evaluator::new();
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
        let object = evaluator.eval(program).expect("Failed to evaluate program");

        write!(stdout, "{object}\n").expect("Failed to write to stdout");
    }
}
