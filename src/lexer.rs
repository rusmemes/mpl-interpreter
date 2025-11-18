use std::vec;
use crate::token::{Token, lookup_ident, lookup_number};

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
    prev_token: Option<Token>,
}

impl Lexer {
    pub fn new(input: &str) -> Lexer {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: Default::default(),
            prev_token: None,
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

    pub fn next_token(&mut self) -> Result<Vec<Token>, String> {
        self.skip_whitespace();

        let tokens: Vec<Token> = match self.ch {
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
            '-' => {
                self.read_char();
                let prev_token = self.prev_token.take();
                if let Some(prev_token) = prev_token {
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
                    {
                        if Lexer::is_valid_ident_part(self.ch) {
                            let ident_literal: String = self.read_ident_literal();
                            let token = lookup_ident(&ident_literal);
                            if let Token::Ident(_) = token {
                                vec![Token::LParen, Token::Int(-1), Token::Asterisk, token, Token::RParen]
                            } else {
                                vec![Token::Minus]
                            }
                        } else if self.ch.is_numeric() {
                            let mut literal: String = self.read_numeric_literal();
                            literal.insert(0, '-');
                            vec![lookup_number(&literal)?]
                        } else {
                            vec![Token::Minus]
                        }
                    } else {
                        vec![Token::Minus]
                    }
                } else if prev_token.is_none() && self.ch.is_numeric() {
                    let mut literal: String = self.read_numeric_literal();
                    literal.insert(0, '-');
                    vec![lookup_number(&literal)?]
                } else {
                    vec![Token::Minus]
                }
            }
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
            _ => {
                if Lexer::is_valid_ident_part(self.ch) {
                    let ident_literal: String = self.read_ident_literal();
                    vec![lookup_ident(&ident_literal)]
                } else if self.ch.is_numeric() {
                    let literal: String = self.read_numeric_literal();
                    vec![lookup_number(&literal)?]
                } else {
                    vec![Token::Illegal(self.ch)]
                }
            }
        };
        if !tokens.is_empty() {
            let last = tokens.last().unwrap().clone();
            self.prev_token = Some(last);
        }
        Ok(tokens)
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
    fn test_next_token() {
        let input = r#"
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

        let expected: Vec<Vec<Token>> = vec![
            vec![Token::Let],
            vec![Token::Ident("five_point_1".to_string())],
            vec![Token::Assign],
            vec![Token::Double(5.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("ten".to_string())],
            vec![Token::Assign],
            vec![Token::Int(10)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("minus".to_string())],
            vec![Token::Assign],
            vec![Token::Function],
            vec![Token::LParen],
            vec![Token::Ident("x".to_string())],
            vec![Token::Comma],
            vec![Token::Ident("y".to_string())],
            vec![Token::RParen],
            vec![Token::LBrace],
            vec![Token::Ident("x".to_string())],
            vec![Token::Minus],
            vec![Token::Ident("y".to_string())],
            vec![Token::Semicolon],
            vec![Token::RBrace],
            vec![Token::Let],
            vec![Token::Ident("result".to_string())],
            vec![Token::Assign],
            vec![Token::Ident("minus".to_string())],
            vec![Token::LParen],
            vec![Token::Ident("five".to_string())],
            vec![Token::Comma],
            vec![Token::Ident("ten".to_string())],
            vec![Token::RParen],
            vec![Token::Semicolon],
            vec![Token::Bang],
            vec![Token::Minus],
            vec![Token::Slash],
            vec![Token::Asterisk],
            vec![Token::Int(5)],
            vec![Token::Semicolon],
            vec![Token::Int(5)],
            vec![Token::Lt],
            vec![Token::Int(10)],
            vec![Token::Gt],
            vec![Token::Int(5)],
            vec![Token::Semicolon],
            vec![Token::If],
            vec![Token::Int(5)],
            vec![Token::Lt],
            vec![Token::Int(10)],
            vec![Token::LBrace],
            vec![Token::Return],
            vec![Token::True],
            vec![Token::Semicolon],
            vec![Token::RBrace],
            vec![Token::Else],
            vec![Token::LBrace],
            vec![Token::Return],
            vec![Token::False],
            vec![Token::Semicolon],
            vec![Token::RBrace],
            vec![Token::Int(10)],
            vec![Token::Eq],
            vec![Token::Int(10)],
            vec![Token::Semicolon],
            vec![Token::Int(10)],
            vec![Token::NotEq],
            vec![Token::Int(9)],
            vec![Token::Semicolon],
            vec![Token::Int(-1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("minus_five_point_1".to_string())],
            vec![Token::Assign],
            vec![Token::Double(-5.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("minus_ten".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-10)],
            vec![Token::Semicolon],
            vec![Token::Int(10)],
            vec![Token::Eq],
            vec![Token::Int(-10)],
            vec![Token::Semicolon],
            vec![Token::Int(10)],
            vec![Token::NotEq],
            vec![Token::Int(-9)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-1)],
            vec![Token::Minus],
            vec![Token::Int(-2)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Double(-3.1)],
            vec![Token::Plus],
            vec![Token::Int(-2)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-3)],
            vec![Token::Minus],
            vec![Token::Double(-2.3)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-3)],
            vec![Token::Plus],
            vec![Token::Double(-2.3)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-3)],
            vec![Token::Plus],
            vec![Token::Double(2.3)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-3)],
            vec![Token::Plus],
            vec![Token::Int(1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Double(-1.2)],
            vec![Token::NotEq],
            vec![Token::Int(-2)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(1)],
            vec![Token::NotEq],
            vec![Token::Double(-2.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-1)],
            vec![Token::NotEq],
            vec![Token::Double(2.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-1)],
            vec![Token::Eq],
            vec![Token::Int(-2)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Double(1.2)],
            vec![Token::Eq],
            vec![Token::Double(-2.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-1)],
            vec![Token::Eq],
            vec![Token::Double(2.1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("x".to_string())],
            vec![Token::Assign],
            vec![Token::Int(-3)],
            vec![Token::Plus],
            vec![Token::Int(-1)],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("f".to_string())],
            vec![Token::Assign],
            vec![Token::Function],
            vec![Token::LParen],
            vec![Token::Ident("x".to_string())],
            vec![Token::Comma],
            vec![Token::Ident("y".to_string())],
            vec![Token::RParen],
            vec![Token::LBrace],
            vec![Token::Ident("x".to_string())],
            vec![Token::Asterisk],
            vec![Token::Minus],
            vec![Token::LParen],
            vec![Token::LParen, Token::Int(-1), Token::Asterisk, Token::Ident("y".to_string()), Token::RParen],
            vec![Token::Slash],
            vec![Token::LParen, Token::Int(-1), Token::Asterisk, Token::Ident("x".to_string()), Token::RParen],
            vec![Token::RParen],
            vec![Token::RBrace],
            vec![Token::Semicolon],
            vec![Token::Let],
            vec![Token::Ident("f".to_string())],
            vec![Token::Assign],
            vec![Token::Function],
            vec![Token::LParen],
            vec![Token::Ident("x".to_string())],
            vec![Token::RParen],
            vec![Token::LBrace],
            vec![Token::Double(-2.3)],
            vec![Token::Asterisk],
            vec![Token::Minus],
            vec![Token::LParen],
            vec![Token::LParen, Token::Int(-1), Token::Asterisk, Token::Ident("x".to_string()), Token::RParen],
            vec![Token::Minus],
            vec![Token::Int(-1)],
            vec![Token::RParen],
            vec![Token::RBrace],
            vec![Token::Semicolon],

            vec![Token::Eof],
        ];

        let mut lexer = lexer::Lexer::new(input);

        for (_, exp_token) in expected.into_iter().enumerate() {
            let next_token = lexer.next_token();
            assert_eq!(exp_token, next_token.unwrap());
        }
    }
}
