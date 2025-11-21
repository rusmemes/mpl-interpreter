use std::io::{Stdin, Stdout, Write};

use crate::lexer::{Lexer};
use crate::token::{Token};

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

        let mut lexer: Lexer = Lexer::new(&buffer);

        'outer: loop {
            match lexer.next_tokens() {
                Ok(v) => {
                    for t in v {
                        match t {
                            Token::Eof => break 'outer,
                            _ => write!(stdout, "{t:?}\n").expect("Token should have been written")
                        }
                    }
                }
                Err(error) => {
                    write!(stdout, "Error: {error}\n").expect("Token should have been written");
                }
            }
        }
    }
}
