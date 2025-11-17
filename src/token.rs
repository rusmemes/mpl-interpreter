use crate::token::Token2::{Double, Int};

#[derive(Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub literal: String,
}

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    Illegal,
    Eof,

    Ident,
    Int,

    Assign,
    Plus,
    Minus,
    Bang,
    Asterisk,
    Slash,
    Lt,
    Gt,
    
    Comma,
    Semicolon,

    LParen,
    RParen,
    LBrace,
    RBrace,

    Function,
    Let,
    If,
    Else,
    Return,
    True,
    False,
    Eq,
    NotEq,
}

#[derive(Debug, PartialEq)]
pub enum Token2 {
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

pub fn lookup_number(literal: &str) -> Result<Token2, String> {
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
        "fn" => Token {
            kind: TokenKind::Function,
            literal: "fn".to_string(),
        },
        "let" => Token {
            kind: TokenKind::Let,
            literal: "let".to_string(),
        },
        "if" => Token {
            kind: TokenKind::If,
            literal: "if".to_string(),
        },
        "else" => Token {
            kind: TokenKind::Else,
            literal: "else".to_string(),
        },
        "return" => Token {
            kind: TokenKind::Return,
            literal: "return".to_string(),
        },
        "true" => Token {
            kind: TokenKind::True,
            literal: "true".to_string(),
        },
        "false" => Token {
            kind: TokenKind::False,
            literal: "false".to_string(),
        },
        _ => Token {
            kind: TokenKind::Ident,
            literal: ident.to_string(),
        }
    }
}

pub fn lookup_ident2(ident: &str) -> Token2 {
    match ident {
        "fn" => Token2::Function,
        "let" => Token2::Let,
        "if" => Token2::If,
        "else" => Token2::Else,
        "return" => Token2::Return,
        "true" => Token2::True,
        "false" => Token2::False,
        _ => Token2::Ident(ident.to_string()),
    }
}
