use std::io;

mod ast;
mod lexer;
mod repl;
mod token;
mod parser;
mod object;
mod evaluator;

use crate::repl::start;

fn main() {
    println!("Hello! This is the REPL program for Monkey Programming Language!");
    println!("Feel free to type in commands");
    start(io::stdin(), io::stdout());
}
