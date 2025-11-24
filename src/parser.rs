use crate::ast::{
    DoubleLiteral, ExpressionNode, ExpressionStatement, Identifier, IntegerLiteral, LetStatement,
    Program, ReturnStatement, StatementNode,
};
use crate::lexer::Lexer;
use crate::token::Token;

enum PrecedenceLevel {
    Lowest = 0,
    Equals = 1,
    LessGreater = 2,
    Sum = 3,
    Product = 4,
    Prefix = 5,
    Call = 6,
}

struct Parser {
    lexer: Lexer,
    current_token: Option<Token>,
    peek_token: Option<Token>,
}

impl Parser {
    fn new(mut lexer: Lexer) -> Result<Parser, String> {
        Ok(Parser {
            current_token: Some(lexer.next_token()?),
            peek_token: Some(lexer.next_token()?),
            lexer,
        })
    }

    fn next_tokens(&mut self) -> Result<(), String> {
        self.current_token = self.peek_token.take();
        self.peek_token = Some(self.lexer.next_token()?);
        Ok(())
    }

    fn parse(&mut self) -> Result<Program, String> {
        let mut statements = vec![];

        while !self.curr_token_is(&Token::Eof) {
            statements.push(self.parse_statement()?);
        }

        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<StatementNode, String> {
        match &self.current_token {
            None => Err(format!(
                "Unexpected current token: {:?}",
                self.current_token
            )),
            Some(token) => match token {
                Token::Let => self.parse_let_statement(),
                Token::Return => self.parse_return_statement(),
                _ => self.parse_expression_statement(),
            },
        }
    }

    fn parse_expression_statement(&mut self) -> Result<StatementNode, String> {
        Ok(StatementNode::Expression(ExpressionStatement {
            token: self.current_token.as_ref().map(|t| t.clone()).unwrap(),
            expression: Some(self.parse_expression(PrecedenceLevel::Lowest)?),
        }))
    }

    fn parse_expression(
        &mut self,
        _precedence_level: PrecedenceLevel,
    ) -> Result<ExpressionNode, String> {
        match &self.current_token.as_ref().unwrap() {
            Token::Ident(_) => self.parse_identifier_expr(),
            Token::Int(_) => self.parse_int_expr(),
            Token::Double(_) => self.parse_double_expr(),
            Token::Bang => self.parse_bang_expr(),
            other => Err(format!("Unexpected current token: {:?}", other)),
        }
    }

    fn parse_bang_expr(&mut self) -> Result<ExpressionNode, String> {
        self.next_tokens()?;
        Ok(ExpressionNode::Bang(Box::new(
            self.parse_expression(PrecedenceLevel::Prefix)?,
        )))
    }

    fn parse_double_expr(&mut self) -> Result<ExpressionNode, String> {
        let result = Ok(ExpressionNode::Double(DoubleLiteral {
            token: self.current_token.take().unwrap(),
        }));
        if let Some(token) = &self.peek_token {
            if token == &Token::Semicolon {
                self.next_tokens()?;
                self.next_tokens()?;
            } else {
                self.next_tokens()?;
            }
        }
        result
    }

    fn parse_int_expr(&mut self) -> Result<ExpressionNode, String> {
        let result = Ok(ExpressionNode::Integer(IntegerLiteral {
            token: self.current_token.take().unwrap(),
        }));
        if let Some(token) = &self.peek_token {
            if token == &Token::Semicolon {
                self.next_tokens()?;
                self.next_tokens()?;
            } else {
                self.next_tokens()?;
            }
        }
        result
    }

    fn parse_identifier_expr(&mut self) -> Result<ExpressionNode, String> {
        let result = Ok(ExpressionNode::IdentifierNode(Identifier {
            token: self.current_token.take().unwrap(),
        }));
        if let Some(token) = &self.peek_token {
            if token == &Token::Semicolon {
                self.next_tokens()?;
                self.next_tokens()?;
            } else {
                self.next_tokens()?;
            }
        }
        result
    }

    fn parse_let_statement(&mut self) -> Result<StatementNode, String> {
        if let Some(Token::Ident(_)) = &self.peek_token {
            let statement_node = StatementNode::Let(LetStatement {
                value: None,
                identifier: Identifier {
                    token: self.peek_token.take().unwrap(),
                },
                token: self.current_token.take().unwrap(),
            });

            self.next_tokens()?;
            if let Some(Token::Assign) = &self.peek_token {
                self.next_tokens()?;
                while !self.curr_token_is(&Token::Semicolon) && !self.curr_token_is(&Token::Eof) {
                    self.next_tokens()?;
                }
                self.next_tokens()?;
                Ok(statement_node)
            } else {
                Err(format!("Unexpected peek token: {:?}", self.peek_token))
            }
        } else {
            Err(format!("Unexpected peek token: {:?}", self.peek_token))
        }
    }

    fn parse_return_statement(&mut self) -> Result<StatementNode, String> {
        let statement_node = StatementNode::Return(ReturnStatement {
            token: self.current_token.take().unwrap(),
            value: None,
        });

        self.next_tokens()?;
        while !self.curr_token_is(&Token::Semicolon) && !self.curr_token_is(&Token::Eof) {
            self.next_tokens()?;
        }
        self.next_tokens()?;
        Ok(statement_node)
    }

    fn curr_token_is(&self, expected: &Token) -> bool {
        if let Some(token) = &self.current_token {
            token == expected
        } else {
            false
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ast::{DoubleLiteral, ExpressionNode, IntegerLiteral, Node, StatementNode};
    use crate::lexer::Lexer;
    use crate::parser::Identifier;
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

    #[test]
    fn test_return_statements() {
        let input = r#"
        return 42;
        return 1+2;
        return func(1,2,-x);
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 3);

        for node in statements {
            assert_eq!("return", &node.token_literal());
        }
    }

    #[test]
    fn test_integer_literal_expression() {
        let input = "-42";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let mut statements = program.statements;
        assert_eq!(statements.len(), 1);
        let node = statements.remove(0);
        assert_eq!("-42", &node.token_literal());
        match &node {
            StatementNode::Expression(expression) => {
                match expression.token {
                    Token::Int(value) => assert_eq!(value, -42),
                    _ => panic!(),
                }
                match expression.expression.as_ref().unwrap() {
                    ExpressionNode::Integer(IntegerLiteral { token }) => match token {
                        Token::Int(value) => assert_eq!(*value, -42),
                        _ => panic!(),
                    },
                    _ => panic!(),
                }
            }
            _ => panic!(),
        }
    }

    #[test]
    fn test_double_literal_expression() {
        let input = "-2.45";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let mut statements = program.statements;
        assert_eq!(statements.len(), 1);
        let node = statements.remove(0);
        assert_eq!("-2.45", &node.token_literal());
        match &node {
            StatementNode::Expression(expression) => {
                match expression.token {
                    Token::Double(value) => assert_eq!(value, -2.45),
                    _ => panic!(),
                }
                match expression.expression.as_ref().unwrap() {
                    ExpressionNode::Double(DoubleLiteral { token }) => match token {
                        Token::Double(value) => assert_eq!(*value, -2.45),
                        _ => panic!(),
                    },
                    _ => panic!(),
                }
            }
            _ => panic!(),
        }
    }

    #[test]
    fn test_identifier_expression() {
        let input = r#"foobar;"#;
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 1);
        match &statements[0] {
            StatementNode::Expression(expression_statement) => {
                assert_eq!(expression_statement.token_literal(), "foobar");
                assert_eq!(expression_statement.print_string(), "foobar");
                match &expression_statement.token {
                    Token::Ident(literal) => assert_eq!(literal, "foobar"),
                    _ => panic!(),
                }
                match expression_statement.expression.as_ref().unwrap() {
                    ExpressionNode::IdentifierNode(Identifier { token }) => match token {
                        Token::Ident(literal) => assert_eq!(literal, "foobar"),
                        _ => panic!(),
                    },
                    _ => panic!(),
                }
            }
            _ => panic!(),
        }
    }

    #[test]
    fn test_bang_expression() {

        let input = r#"!foobar;"#;
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 1);

        match &statements[0] {
            StatementNode::Expression(expression_statement) => {

                assert_eq!(expression_statement.token_literal(), "!");
                assert_eq!(expression_statement.print_string(), "!foobar");
                assert_eq!(&expression_statement.token, &Token::Bang);

                match expression_statement.expression.as_ref().unwrap() {
                    ExpressionNode::Bang(b) => {
                        assert_eq!(b.token_literal(), "foobar");
                        assert_eq!(b.print_string(), "foobar");

                        match b.as_ref() {
                            ExpressionNode::IdentifierNode(Identifier { token }) => {
                                match token {
                                    Token::Ident(literal) => assert_eq!(literal, "foobar"),
                                    _ => panic!(),
                                }
                            }
                            _ => panic!(),
                        }
                    }
                    _ => panic!(),
                }
            }
            _ => panic!(),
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
                    }
                    other => panic!("Expected ident, got {:?}", other),
                }
            }
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
    }
}
