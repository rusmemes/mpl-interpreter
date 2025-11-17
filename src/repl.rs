use std::io::{Stdin, Stdout, Write};

use crate::lexer::{Lexer};
use crate::token::{Token2, TokenKind};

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

        loop {
            let token = lexer.next_token();
            if token.kind == TokenKind::Eof {
                break;
            }
            write!(stdout, "{token:?}\n").expect("Token should have been written");
        }
    }
}

pub fn start2(stdin: Stdin, mut stdout: Stdout) {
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

        loop {
            match lexer.next_token2() {
                Ok(t) => {
                    match t {
                        Token2::Eof => break,
                        _ => write!(stdout, "{t:?}\n").expect("Token should have been written")
                    }
                }
                Err(error) => {
                    write!(stdout, "Error: {error}\n").expect("Token should have been written");
                }
            }
        }
    }
}
