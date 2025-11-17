use crate::token::{lookup_ident, lookup_ident2, lookup_number, Token, Token2, TokenKind};

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    read_position: usize,
    ch: char,
}

impl Lexer {
    pub fn new(input: &str) -> Lexer {
        let mut lexer = Lexer {
            input: input.chars().collect(),
            position: 0,
            read_position: 0,
            ch: Default::default(),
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

    pub fn next_token(&mut self) -> Token {

        self.skip_whitespace();

        let token = match self.ch {
            '=' => {
                let mut token = Lexer::new_token(TokenKind::Assign, self.ch);
                self.read_char();
                if self.ch == '=' {
                    token = Token {
                        kind: TokenKind::Eq,
                        literal: "==".to_string(),
                    };
                    self.read_char();
                }
                token
            },
            '+' => {
                let token = Lexer::new_token(TokenKind::Plus, self.ch);
                self.read_char();
                token
            },
            '(' => {
                let token = Lexer::new_token(TokenKind::LParen, self.ch);
                self.read_char();
                token
            },
            ')' => {
                let token = Lexer::new_token(TokenKind::RParen, self.ch);
                self.read_char();
                token
            },
            '{' => {
                let token = Lexer::new_token(TokenKind::LBrace, self.ch);
                self.read_char();
                token
            },
            '}' => {
                let token = Lexer::new_token(TokenKind::RBrace, self.ch);
                self.read_char();
                token
            },
            ',' => {
                let token = Lexer::new_token(TokenKind::Comma, self.ch);
                self.read_char();
                token
            },
            ';' => {
                let token = Lexer::new_token(TokenKind::Semicolon, self.ch);
                self.read_char();
                token
            },
            '\0' => Lexer::new_token(TokenKind::Eof, self.ch),
            '-' => {
                let token = Lexer::new_token(TokenKind::Minus, self.ch);
                self.read_char();
                token
            },
            '!' => {
                let mut token = Lexer::new_token(TokenKind::Bang, self.ch);
                self.read_char();
                if self.ch == '=' {
                    token = Token {
                        kind: TokenKind::NotEq,
                        literal: "!=".to_string(),
                    };
                    self.read_char();
                }
                token
            },
            '/' => {
                let token = Lexer::new_token(TokenKind::Slash, self.ch);
                self.read_char();
                token
            },
            '*' => {
                let token = Lexer::new_token(TokenKind::Asterisk, self.ch);
                self.read_char();
                token
            },
            '<' => {
                let token = Lexer::new_token(TokenKind::Lt, self.ch);
                self.read_char();
                token
            },
            '>' => {
                let token = Lexer::new_token(TokenKind::Gt, self.ch);
                self.read_char();
                token
            },
            _ => {
                if Lexer::is_valid_ident_part(self.ch) {
                    let ident_literal: String = self.read_ident_literal();
                    lookup_ident(&ident_literal)
                } else if self.ch.is_numeric() {
                    let literal: String = self.read_numeric_literal();
                    Token {
                        kind: TokenKind::Int,
                        literal: String::from(literal),
                    }
                } else {
                    Lexer::new_token(TokenKind::Illegal, self.ch)
                }
            },
        };

        token
    }

    pub fn next_token2(&mut self) -> Result<Token2, String> {

        self.skip_whitespace();

        let token = match self.ch {
            '=' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    Token2::Eq
                } else {
                    Token2::Assign
                }
            },
            '+' => {
                self.read_char();
                Token2::Plus
            },
            '(' => {
                self.read_char();
                Token2::LParen
            },
            ')' => {
                self.read_char();
                Token2::RParen
            },
            '{' => {
                self.read_char();
                Token2::LBrace
            },
            '}' => {
                self.read_char();
                Token2::RBrace
            },
            ',' => {
                self.read_char();
                Token2::Comma
            },
            ';' => {
                self.read_char();
                Token2::Semicolon
            },
            '-' => {
                self.read_char();
                Token2::Minus
            },
            '!' => {
                self.read_char();
                if self.ch == '=' {
                    self.read_char();
                    Token2::NotEq
                } else {
                    Token2::Bang
                }
            },
            '/' => {
                self.read_char();
                Token2::Slash
            },
            '*' => {
                self.read_char();
                Token2::Asterisk
            },
            '<' => {
                self.read_char();
                if self.ch == '>' {
                    self.read_char();
                    Token2::NotEq
                } else {
                    Token2::Lt
                }
            },
            '>' => {
                self.read_char();
                Token2::Gt
            },
            '\0' => Token2::Eof,
            _ => {
                if Lexer::is_valid_ident_part(self.ch) {
                    let ident_literal: String = self.read_ident_literal();
                    lookup_ident2(&ident_literal)
                } else if self.ch.is_numeric() {
                    let literal: String = self.read_numeric_literal();
                    lookup_number(&literal)?
                } else {
                    Token2::Illegal(self.ch)
                }
            },
        };
        Ok(token)
    }

    fn new_token(kind: TokenKind, ch: char) -> Token {
        Token {
            kind,
            literal: ch.to_string(),
        }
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
    use crate::token::{Token, Token2, TokenKind};

    #[test]
    fn test_next_token() {
        let input = r#"
        let five = 5;
        let ten = 10;

        let add = fn(x, y) {
            x + y;
        }

        let result = add(five, ten);
        !-/*5;
        5 < 10 > 5;

        if 5 < 10 {
            return true;
        } else {
            return false;
        }

        10 == 10;
        10 != 9;
        "#;

        let expected: Vec<Token> = vec![
            Token { kind: TokenKind::Let, literal: "let".to_string(), },
            Token { kind: TokenKind::Ident, literal: "five".to_string(), },
            Token { kind: TokenKind::Assign, literal: "=".to_string(), },
            Token { kind: TokenKind::Int, literal: "5".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Let, literal: "let".to_string(), },
            Token { kind: TokenKind::Ident, literal: "ten".to_string(), },
            Token { kind: TokenKind::Assign, literal: "=".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Let, literal: "let".to_string(), },
            Token { kind: TokenKind::Ident, literal: "add".to_string(), },
            Token { kind: TokenKind::Assign, literal: "=".to_string(), },
            Token { kind: TokenKind::Function, literal: "fn".to_string(), },
            Token { kind: TokenKind::LParen, literal: "(".to_string(), },
            Token { kind: TokenKind::Ident, literal: "x".to_string(), },
            Token { kind: TokenKind::Comma, literal: ",".to_string(), },
            Token { kind: TokenKind::Ident, literal: "y".to_string(), },
            Token { kind: TokenKind::RParen, literal: ")".to_string(), },
            Token { kind: TokenKind::LBrace, literal: "{".to_string(), },
            Token { kind: TokenKind::Ident, literal: "x".to_string(), },
            Token { kind: TokenKind::Plus, literal: "+".to_string(), },
            Token { kind: TokenKind::Ident, literal: "y".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::RBrace, literal: "}".to_string(), },
            Token { kind: TokenKind::Let, literal: "let".to_string(), },
            Token { kind: TokenKind::Ident, literal: "result".to_string(), },
            Token { kind: TokenKind::Assign, literal: "=".to_string(), },
            Token { kind: TokenKind::Ident, literal: "add".to_string(), },
            Token { kind: TokenKind::LParen, literal: "(".to_string(), },
            Token { kind: TokenKind::Ident, literal: "five".to_string(), },
            Token { kind: TokenKind::Comma, literal: ",".to_string(), },
            Token { kind: TokenKind::Ident, literal: "ten".to_string(), },
            Token { kind: TokenKind::RParen, literal: ")".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Bang, literal: "!".to_string(), },
            Token { kind: TokenKind::Minus, literal: "-".to_string(), },
            Token { kind: TokenKind::Slash, literal: "/".to_string(), },
            Token { kind: TokenKind::Asterisk, literal: "*".to_string(), },
            Token { kind: TokenKind::Int, literal: "5".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Int, literal: "5".to_string(), },
            Token { kind: TokenKind::Lt, literal: "<".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::Gt, literal: ">".to_string(), },
            Token { kind: TokenKind::Int, literal: "5".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::If, literal: "if".to_string(), },
            Token { kind: TokenKind::Int, literal: "5".to_string(), },
            Token { kind: TokenKind::Lt, literal: "<".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::LBrace, literal: "{".to_string(), },
            Token { kind: TokenKind::Return, literal: "return".to_string(), },
            Token { kind: TokenKind::True, literal: "true".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::RBrace, literal: "}".to_string(), },
            Token { kind: TokenKind::Else, literal: "else".to_string(), },
            Token { kind: TokenKind::LBrace, literal: "{".to_string(), },
            Token { kind: TokenKind::Return, literal: "return".to_string(), },
            Token { kind: TokenKind::False, literal: "false".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::RBrace, literal: "}".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::Eq, literal: "==".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Int, literal: "10".to_string(), },
            Token { kind: TokenKind::NotEq, literal: "!=".to_string(), },
            Token { kind: TokenKind::Int, literal: "9".to_string(), },
            Token { kind: TokenKind::Semicolon, literal: ";".to_string(), },
            Token { kind: TokenKind::Eof, literal: "\0".to_string(), },
        ];

        let mut lexer = lexer::Lexer::new(input);

        for (_, exp_token) in expected.into_iter().enumerate() {
            let next_token = lexer.next_token();
            assert_eq!(exp_token.literal, next_token.literal);
            assert_eq!(exp_token.kind, next_token.kind);
        }
    }

    #[test]
    fn test_next_token2() {
        let input = r#"
        let five_point_1 = 5.1;
        let ten = 10;

        let add = fn(x, y) {
            x + y;
        }

        let result = add(five, ten);
        !-/*5;
        5 < 10 > 5;

        if 5 < 10 {
            return true;
        } else {
            return false;
        }

        10 == 10;
        10 != 9;
        "#;

        let expected: Vec<Token2> = vec![
            Token2::Let,
            Token2::Ident("five_point_1".to_string()),
            Token2::Assign,
            Token2::Double(5.1),
            Token2::Semicolon,
            Token2::Let,
            Token2::Ident("ten".to_string()),
            Token2::Assign,
            Token2::Int(10),
            Token2::Semicolon,
            Token2::Let,
            Token2::Ident("add".to_string()),
            Token2::Assign,
            Token2::Function,
            Token2::LParen,
            Token2::Ident("x".to_string()),
            Token2::Comma,
            Token2::Ident("y".to_string()),
            Token2::RParen,
            Token2::LBrace,
            Token2::Ident("x".to_string()),
            Token2::Plus,
            Token2::Ident("y".to_string()),
            Token2::Semicolon,
            Token2::RBrace,
            Token2::Let,
            Token2::Ident("result".to_string()),
            Token2::Assign,
            Token2::Ident("add".to_string()),
            Token2::LParen,
            Token2::Ident("five".to_string()),
            Token2::Comma,
            Token2::Ident("ten".to_string()),
            Token2::RParen,
            Token2::Semicolon,
            Token2::Bang,
            Token2::Minus,
            Token2::Slash,
            Token2::Asterisk,
            Token2::Int(5),
            Token2::Semicolon,
            Token2::Int(5),
            Token2::Lt,
            Token2::Int(10),
            Token2::Gt,
            Token2::Int(5),
            Token2::Semicolon,
            Token2::If,
            Token2::Int(5),
            Token2::Lt,
            Token2::Int(10),
            Token2::LBrace,
            Token2::Return,
            Token2::True,
            Token2::Semicolon,
            Token2::RBrace,
            Token2::Else,
            Token2::LBrace,
            Token2::Return,
            Token2::False,
            Token2::Semicolon,
            Token2::RBrace,
            Token2::Int(10),
            Token2::Eq,
            Token2::Int(10),
            Token2::Semicolon,
            Token2::Int(10),
            Token2::NotEq,
            Token2::Int(9),
            Token2::Semicolon,
            Token2::Eof,
        ];

        let mut lexer = lexer::Lexer::new(input);

        for (_, exp_token) in expected.into_iter().enumerate() {
            let next_token = lexer.next_token2();
            assert_eq!(exp_token, next_token.unwrap());
        }
    }
}
