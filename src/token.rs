use crate::token::Token::{Double, Int};

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Illegal(char),
    Eof,
    Ident(String),
    Int(i64),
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

impl Token {
    pub fn literal(&self) -> String {
        match &self {
            Token::Ident(literal) => format!("{}", literal),
            Token::Int(literal) => format!("{}", literal),
            Token::Double(literal) => format!("{}", literal),
            Token::Illegal(literal) => format!("{}", literal),
            Token::Assign => "=".to_string(),
            Token::Plus => "+".to_string(),
            Token::Comma => ",".to_string(),
            Token::Semicolon => ";".to_string(),
            Token::LParen => "(".to_string(),
            Token::RParen => ")".to_string(),
            Token::LBrace => "{".to_string(),
            Token::RBrace => "}".to_string(),
            Token::Function => "fn".to_string(),
            Token::Let => "let".to_string(),
            Token::Minus => "-".to_string(),
            Token::Bang => "!".to_string(),
            Token::Asterisk => "*".to_string(),
            Token::Slash => "/".to_string(),
            Token::Lt => "<".to_string(),
            Token::Gt => ">".to_string(),
            Token::If => "if".to_string(),
            Token::Else => "else".to_string(),
            Token::Return => "return".to_string(),
            Token::True => "true".to_string(),
            Token::False => "false".to_string(),
            Token::Eq => "==".to_string(),
            Token::NotEq => "!=".to_string(),
            Token::Eof => "Eof".to_string(),
        }
    }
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
        literal.parse::<i64>()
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
