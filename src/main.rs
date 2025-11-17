use std::io;

mod token;
mod lexer;
mod repl;

use  crate::repl::{start};

fn main() {
    println!("Hello! This is the REPL program for Monkey Programming Language!");
    println!("Feel free to type in commands");
    start(io::stdin(), io::stdout());
}
