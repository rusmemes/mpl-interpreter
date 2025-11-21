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

#[cfg(test)]
mod test {
    use crate::ast::{Node, StatementNode};
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use crate::token::Token;

    #[test]
    fn test_let_statements() {
        let input = r#"
        let x = 5;
        let y= 10;
        let foobar = 838383;
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 3);

        let expected = vec!["x", "y", "foobar"];
        for (id, node) in statements.iter().enumerate() {
            let identifier = expected[id];
            test_let_statement(identifier, node);
        }
    }

    fn test_let_statement(expected: &str, actual: &StatementNode) {

        assert_eq!("let", &actual.token_literal());

        match actual {
            StatementNode::Let(stmt) => {
                let token = &stmt.identifier.token;
                match token {
                    Token::Ident(actual) => {
                        assert_eq!(expected, actual);
                    },
                    other => panic!("Expected ident, got {:?}", other),
                }
            },
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
    }
}
