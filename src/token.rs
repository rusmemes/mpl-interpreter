use crate::token::Token::{Double, Int};

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Illegal(char),
    Eof,
    Ident(String),
    Int(i32),
    Double(f64),
    Assign,
    Plus,
    Comma,
    Semicolon,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Function,
    Let,
    Minus,
    Bang,
    Asterisk,
    Slash,
    Lt,
    Gt,
    If,
    Else,
    Return,
    True,
    False,
    Eq,
    NotEq,
}

pub fn lookup_number(literal: &str) -> Result<Token, String> {
    if literal.contains('.') {
        if literal.ends_with('.') {
            Err(format!("failed to parse as double {}", literal))
        } else {
            literal.parse::<f64>()
                .map(Double)
                .map_err(|_| format!("failed to parse as double {}", literal))
        }
    } else {
        literal.parse::<i32>()
            .map(Int)
            .map_err(|_| format!("failed to parse as double {}", literal))
    }
}

pub fn lookup_ident(ident: &str) -> Token {
    match ident {
        "fn" => Token::Function,
        "let" => Token::Let,
        "if" => Token::If,
        "else" => Token::Else,
        "return" => Token::Return,
        "true" => Token::True,
        "false" => Token::False,
        _ => Token::Ident(ident.to_string()),
    }
}
