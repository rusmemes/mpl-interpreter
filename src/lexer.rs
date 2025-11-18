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

    pub fn next_token(&mut self) -> Result<Token, String> {
        self.skip_whitespace();

        let token = match self.ch {
            '=' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    Token::Eq
                } else {
                    Token::Assign
                }
            }
            '+' => {
                self.read_char();
                Token::Plus
            }
            '(' => {
                self.read_char();
                Token::LParen
            }
            ')' => {
                self.read_char();
                Token::RParen
            }
            '{' => {
                self.read_char();
                Token::LBrace
            }
            '}' => {
                self.read_char();
                Token::RBrace
            }
            ',' => {
                self.read_char();
                Token::Comma
            }
            ';' => {
                self.read_char();
                Token::Semicolon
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
                            let mut ident_literal: String = self.read_ident_literal();
                            ident_literal.insert(0, '-');
                            lookup_ident(&ident_literal)
                        } else if self.ch.is_numeric() {
                            let mut literal: String = self.read_numeric_literal();
                            literal.insert(0, '-');
                            lookup_number(&literal)?
                        } else {
                            Token::Minus
                        }
                    } else {
                        Token::Minus
                    }
                } else if prev_token.is_none() && self.ch.is_numeric() {
                    let mut literal: String = self.read_numeric_literal();
                    literal.insert(0, '-');
                    lookup_number(&literal)?
                } else {
                    Token::Minus
                }
            }
            '!' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    Token::NotEq
                } else {
                    Token::Bang
                }
            }
            '/' => {
                self.read_char();
                Token::Slash
            }
            '*' => {
                self.read_char();
                Token::Asterisk
            }
            '<' => {
                self.read_char();
                if self.ch == '>' {
                    self.read_char();
                    Token::NotEq
                } else {
                    Token::Lt
                }
            }
            '>' => {
                self.read_char();
                Token::Gt
            }
            '\0' => Token::Eof,
            _ => {
                if Lexer::is_valid_ident_part(self.ch) {
                    let ident_literal: String = self.read_ident_literal();
                    lookup_ident(&ident_literal)
                } else if self.ch.is_numeric() {
                    let literal: String = self.read_numeric_literal();
                    lookup_number(&literal)?
                } else {
                    Token::Illegal(self.ch)
                }
            }
        };
        self.prev_token = Some(token.clone());
        Ok(token)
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

        let expected: Vec<Token> = vec![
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
            Token::Minus,
            Token::LParen,
            Token::Ident("-y".to_string()),
            Token::Slash,
            Token::Ident("-x".to_string()),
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
            Token::Minus,
            Token::LParen,
            Token::Ident("-x".to_string()),
            Token::Minus,
            Token::Int(-1),
            Token::RParen,
            Token::RBrace,
            Token::Semicolon,

            Token::Eof,
        ];

        let mut lexer = lexer::Lexer::new(input);

        for (_, exp_token) in expected.into_iter().enumerate() {
            let next_token = lexer.next_token();
            assert_eq!(exp_token, next_token.unwrap());
        }
    }
}
