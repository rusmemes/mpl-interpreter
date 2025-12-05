use crate::token::{Token, lookup_ident, lookup_number};
use std::vec;

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
    prev_token: Option<Token>,
    cache: Vec<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Lexer {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: Default::default(),
            prev_token: None,
            cache: Default::default(),
        };
        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = Default::default();
        } else {
            self.ch = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_whitespace() {
            self.read_char();
        }
    }

    pub fn next_token(&mut self) -> Result<Token, String> {
        if self.cache.is_empty() {
            self.cache = self.next_tokens()?;
        }

        if self.cache.is_empty() {
            Ok(Token::Eof)
        } else {
            Ok(self.cache.remove(0))
        }
    }

    fn next_tokens(&mut self) -> Result<Vec<Token>, String> {
        self.skip_whitespace();

        let tokens: Vec<Token> = self.parse_tokens()?;
        if !tokens.is_empty() {
            let last = tokens.last().unwrap().clone();
            self.prev_token = Some(last);
        }
        Ok(tokens)
    }

    fn parse_tokens(&mut self) -> Result<Vec<Token>, String> {
        Ok(match self.ch {
            '=' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    vec![Token::Eq]
                } else {
                    vec![Token::Assign]
                }
            }
            '+' => {
                self.read_char();
                vec![Token::Plus]
            }
            '(' => {
                self.read_char();
                vec![Token::LParen]
            }
            ')' => {
                self.read_char();
                vec![Token::RParen]
            }
            '{' => {
                self.read_char();
                vec![Token::LBrace]
            }
            '}' => {
                self.read_char();
                vec![Token::RBrace]
            }
            ',' => {
                self.read_char();
                vec![Token::Comma]
            }
            ';' => {
                self.read_char();
                vec![Token::Semicolon]
            }
            '-' => self.parse_minus()?,
            '!' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    vec![Token::NotEq]
                } else {
                    vec![Token::Bang]
                }
            }
            '/' => {
                self.read_char();
                vec![Token::Slash]
            }
            '*' => {
                self.read_char();
                vec![Token::Asterisk]
            }
            '<' => {
                self.read_char();
                if self.ch == '>' {
                    self.read_char();
                    vec![Token::NotEq]
                } else {
                    vec![Token::Lt]
                }
            }
            '>' => {
                self.read_char();
                vec![Token::Gt]
            }
            '\0' => vec![Token::Eof],
            _ => self.parse_identifier()?,
        })
    }

    fn parse_minus(&mut self) -> Result<Vec<Token>, String> {
        self.read_char();
        let prev_token = self.prev_token.take();
        Ok(if let Some(prev_token) = prev_token {
            if prev_token == Token::Assign
                || prev_token == Token::Semicolon
                || prev_token == Token::Eq
                || prev_token == Token::NotEq
                || prev_token == Token::Minus
                || prev_token == Token::Plus
                || prev_token == Token::LBrace
                || prev_token == Token::LParen
                || prev_token == Token::Asterisk
                || prev_token == Token::Slash
                || prev_token == Token::Bang
                || prev_token == Token::Return
            {
                if Lexer::is_valid_ident_part(self.ch) {
                    let ident_literal: String = self.read_ident_literal();
                    let token = lookup_ident(&ident_literal);
                    if let Token::Ident(_) = token {
                        vec![Token::Int(-1), Token::Asterisk, token]
                    } else {
                        vec![Token::Minus]
                    }
                } else if self.ch.is_numeric() {
                    let mut literal: String = self.read_numeric_literal();
                    if literal.chars().any(|c| c != '0' && c != '.') {
                        literal.insert(0, '-');
                    }
                    vec![lookup_number(&literal)?]
                } else if self.ch == '(' {
                    vec![Token::Int(-1), Token::Asterisk]
                } else {
                    vec![Token::Minus]
                }
            } else {
                vec![Token::Minus]
            }
        } else if prev_token.is_none() {
            if self.ch.is_numeric() {
                let mut literal: String = self.read_numeric_literal();
                if literal.chars().any(|c| c != '0' && c != '.') {
                    literal.insert(0, '-');
                }
                vec![lookup_number(&literal)?]
            } else if self.ch == '(' {
                vec![Token::Int(-1), Token::Asterisk]
            } else {
                vec![Token::Minus]
            }
        } else {
            vec![Token::Minus]
        })
    }

    fn parse_identifier(&mut self) -> Result<Vec<Token>, String> {
        Ok(if Lexer::is_valid_ident_part(self.ch) {
            let ident_literal: String = self.read_ident_literal();
            vec![lookup_ident(&ident_literal)]
        } else if self.ch.is_numeric() {
            let literal: String = self.read_numeric_literal();
            vec![lookup_number(&literal)?]
        } else {
            vec![Token::Illegal(self.ch)]
        })
    }

    fn read_numeric_literal(&mut self) -> String {
        let mut literal = String::new();

        while self.ch.is_numeric() || self.ch == '.' {
            literal.push(self.ch);
            self.read_char();
        }

        literal
    }

    fn read_ident_literal(&mut self) -> String {
        let mut ident = String::new();

        while Lexer::is_valid_ident_part(self.ch) || self.ch.is_numeric() {
            ident.push(self.ch);
            self.read_char();
        }

        ident
    }

    fn is_valid_ident_part(ch: char) -> bool {
        ch.is_alphabetic() || ch == '_'
    }
}

#[cfg(test)]
mod test {
    use crate::lexer;
    use crate::token::Token;

    #[test]
    fn lexer_accepts_not_eq_with_angle_brackets() {
        let input = "1 <> 2";
        let mut lexer = crate::lexer::Lexer::new(input);
        let t1 = lexer.next_token().unwrap(); // 1
        let t2 = lexer.next_token().unwrap(); // should be Illegal or Lt, but is NotEq
        let t3 = lexer.next_token().unwrap(); // should be Illegal or Lt, but is NotEq
        assert_eq!(format!("{:?}", t2), "NotEq");
        assert_eq!(Token::Int(2), t3);
    }

    #[test]
    fn test_next_token() {
        let input = r#"
        !-a;
        let five_point_1 = 5.1;
        let ten = 10;

        let minus = fn(x, y) {
            x - y;
        }

        let result = minus(five, ten);
        !-/*5;
        5 < 10 > 5;

        if 5 < 10 {
            return true;
        } else {
            return false;
        }

        10 == 10;
        10 != 9;
        -1;
        let minus_five_point_1 = -5.1;
        let minus_ten = -10;
        10 == -10;
        10 != -9;
        let x = -1 - -2;
        let x = -3.1 + -2;
        let x = -3 - -2.3;
        let x = -3 + -2.3;
        let x = -3 + 2.3;
        let x = -3 + 1;
        let x = -1.2 != -2;
        let x = 1 != -2.1;
        let x = -1 != 2.1;
        let x = -1 == -2;
        let x = 1.2 == -2.1;
        let x = -1 == 2.1;
        let x = -3 + -1;

        let f = fn(x, y) { x * -(-y / -x) };
        let f = fn(x) { -2.3 * -(-x - -1) };
        "#;

        let expected: Vec<Token> = vec![
            Token::Bang,
            Token::Int(-1),
            Token::Asterisk,
            Token::Ident("a".to_string()),
            Token::Semicolon,
            Token::Let,
            Token::Ident("five_point_1".to_string()),
            Token::Assign,
            Token::Double(5.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("ten".to_string()),
            Token::Assign,
            Token::Int(10),
            Token::Semicolon,
            Token::Let,
            Token::Ident("minus".to_string()),
            Token::Assign,
            Token::Function,
            Token::LParen,
            Token::Ident("x".to_string()),
            Token::Comma,
            Token::Ident("y".to_string()),
            Token::RParen,
            Token::LBrace,
            Token::Ident("x".to_string()),
            Token::Minus,
            Token::Ident("y".to_string()),
            Token::Semicolon,
            Token::RBrace,
            Token::Let,
            Token::Ident("result".to_string()),
            Token::Assign,
            Token::Ident("minus".to_string()),
            Token::LParen,
            Token::Ident("five".to_string()),
            Token::Comma,
            Token::Ident("ten".to_string()),
            Token::RParen,
            Token::Semicolon,
            Token::Bang,
            Token::Minus,
            Token::Slash,
            Token::Asterisk,
            Token::Int(5),
            Token::Semicolon,
            Token::Int(5),
            Token::Lt,
            Token::Int(10),
            Token::Gt,
            Token::Int(5),
            Token::Semicolon,
            Token::If,
            Token::Int(5),
            Token::Lt,
            Token::Int(10),
            Token::LBrace,
            Token::Return,
            Token::True,
            Token::Semicolon,
            Token::RBrace,
            Token::Else,
            Token::LBrace,
            Token::Return,
            Token::False,
            Token::Semicolon,
            Token::RBrace,
            Token::Int(10),
            Token::Eq,
            Token::Int(10),
            Token::Semicolon,
            Token::Int(10),
            Token::NotEq,
            Token::Int(9),
            Token::Semicolon,
            Token::Int(-1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("minus_five_point_1".to_string()),
            Token::Assign,
            Token::Double(-5.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("minus_ten".to_string()),
            Token::Assign,
            Token::Int(-10),
            Token::Semicolon,
            Token::Int(10),
            Token::Eq,
            Token::Int(-10),
            Token::Semicolon,
            Token::Int(10),
            Token::NotEq,
            Token::Int(-9),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-1),
            Token::Minus,
            Token::Int(-2),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Double(-3.1),
            Token::Plus,
            Token::Int(-2),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-3),
            Token::Minus,
            Token::Double(-2.3),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-3),
            Token::Plus,
            Token::Double(-2.3),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-3),
            Token::Plus,
            Token::Double(2.3),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-3),
            Token::Plus,
            Token::Int(1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Double(-1.2),
            Token::NotEq,
            Token::Int(-2),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(1),
            Token::NotEq,
            Token::Double(-2.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-1),
            Token::NotEq,
            Token::Double(2.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-1),
            Token::Eq,
            Token::Int(-2),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Double(1.2),
            Token::Eq,
            Token::Double(-2.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-1),
            Token::Eq,
            Token::Double(2.1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("x".to_string()),
            Token::Assign,
            Token::Int(-3),
            Token::Plus,
            Token::Int(-1),
            Token::Semicolon,
            Token::Let,
            Token::Ident("f".to_string()),
            Token::Assign,
            Token::Function,
            Token::LParen,
            Token::Ident("x".to_string()),
            Token::Comma,
            Token::Ident("y".to_string()),
            Token::RParen,
            Token::LBrace,
            Token::Ident("x".to_string()),
            Token::Asterisk,
            Token::Int(-1),
            Token::Asterisk,
            Token::LParen,
            Token::Int(-1),
            Token::Asterisk,
            Token::Ident("y".to_string()),
            Token::Slash,
            Token::Int(-1),
            Token::Asterisk,
            Token::Ident("x".to_string()),
            Token::RParen,
            Token::RBrace,
            Token::Semicolon,
            Token::Let,
            Token::Ident("f".to_string()),
            Token::Assign,
            Token::Function,
            Token::LParen,
            Token::Ident("x".to_string()),
            Token::RParen,
            Token::LBrace,
            Token::Double(-2.3),
            Token::Asterisk,
            Token::Int(-1),
            Token::Asterisk,
            Token::LParen,
            Token::Int(-1),
            Token::Asterisk,
            Token::Ident("x".to_string()),
            Token::Minus,
            Token::Int(-1),
            Token::RParen,
            Token::RBrace,
            Token::Semicolon,
            Token::Eof,
        ];

        let mut lexer = lexer::Lexer::new(input);

        for exp_token in expected.into_iter() {
            let next_token = lexer.next_token();
            assert_eq!(exp_token, next_token.unwrap());
        }
    }
}
