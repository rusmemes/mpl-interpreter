use crate::ast::Program;
use crate::lexer::Lexer;
use crate::token::Token;

struct Parser {
    lexer: Lexer,
    current_tokens: Option<Token>,
    peek_tokens: Option<Token>,
}

impl Parser {
    fn new(mut lexer: Lexer) -> Result<Parser, String> {
        Ok(Parser {
            current_tokens: Some(lexer.next_token()?),
            peek_tokens: Some(lexer.next_token()?),
            lexer,
        })
    }

    fn next_tokens(&mut self) -> Result<(), String> {
        self.current_tokens = self.peek_tokens.take();
        self.peek_tokens = Some(self.lexer.next_token()?);
        Ok(())
    }

    fn parse(&mut self) -> Result<Program, String> {
        todo!()
    }
}
