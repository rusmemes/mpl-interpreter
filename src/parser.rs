use crate::ast::{ExpressionNode, Program, StatementNode};
use crate::lexer::Lexer;
use crate::token::Token;
use std::rc::Rc;

#[derive(Clone, Copy)]
enum PrecedenceLevel {
    Lowest = 0,
    Equals = 1,
    LessGreater = 2,
    Sum = 3,
    Product = 4,
    Prefix = 5,
    Call = 6,
}

impl PrecedenceLevel {
    fn by(token: &Token) -> PrecedenceLevel {
        match token {
            Token::Plus => PrecedenceLevel::Sum,
            Token::Minus => PrecedenceLevel::Sum,
            Token::Asterisk => PrecedenceLevel::Product,
            Token::Slash => PrecedenceLevel::Product,
            Token::Lt => PrecedenceLevel::LessGreater,
            Token::Gt => PrecedenceLevel::LessGreater,
            Token::Eq => PrecedenceLevel::Equals,
            Token::NotEq => PrecedenceLevel::Equals,
            _ => PrecedenceLevel::Lowest,
        }
    }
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
        let result = Ok(StatementNode::Expression(Some(
            self.parse_expression(PrecedenceLevel::Lowest)?,
        )));

        while let None = self.current_token {
            self.next_tokens()?;
        }

        while self.curr_token_is(&Token::Semicolon)
            || self.peek_token_is(&Token::Semicolon) {
            self.next_tokens()?;
        }

        result
    }

    fn parse_expression(
        &mut self,
        precedence_level: PrecedenceLevel,
    ) -> Result<ExpressionNode, String> {

        let mut left = match &self.current_token.as_ref().unwrap() {
            Token::Ident(_) => self.just_token_wrapper(ExpressionNode::Identifier),
            Token::Int(_) => self.just_token_wrapper(ExpressionNode::Integer),
            Token::Double(_) => self.just_token_wrapper(ExpressionNode::Double),
            Token::Bang => self.parse_bang_expr(),
            other => Err(format!("Unexpected current token: {:?}", other)),
        }?;

        while !self.peek_token_is(&Token::Semicolon)
            && (precedence_level as u8) < (self.peek_precedence() as u8)
        {
            left = self.parse_infix_expression(left)?;
        }

        Ok(left)
    }

    fn parse_infix_expression(&mut self, left: ExpressionNode) -> Result<ExpressionNode, String> {
        self.next_tokens()?;
        let precedence = self.curr_precedence();
        let operator = self.current_token.take().unwrap();
        self.next_tokens()?;
        let right = self.parse_expression(precedence)?;
        Ok(ExpressionNode::Expression(
            Box::new(left),
            operator,
            Box::new(right),
        ))
    }

    fn just_token_wrapper(
        &mut self,
        wrapper: fn(token: Token) -> ExpressionNode,
    ) -> Result<ExpressionNode, String> {
        Ok(wrapper(self.current_token.take().unwrap()))
    }

    fn parse_bang_expr(&mut self) -> Result<ExpressionNode, String> {
        self.next_tokens()?;
        Ok(ExpressionNode::Bang(Box::new(
            self.parse_expression(PrecedenceLevel::Prefix)?,
        )))
    }

    fn parse_let_statement(&mut self) -> Result<StatementNode, String> {
        if let Some(Token::Ident(_)) = &self.peek_token {
            let statement_node = StatementNode::Let(self.peek_token.take().unwrap(), None);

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
        let statement_node = StatementNode::Return(None);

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

    fn peek_token_is(&self, expected: &Token) -> bool {
        if let Some(token) = &self.peek_token {
            token == expected
        } else {
            false
        }
    }

    fn peek_precedence(&self) -> PrecedenceLevel {
        self.peek_token
            .as_ref()
            .map(PrecedenceLevel::by)
            .unwrap_or(PrecedenceLevel::Lowest)
    }

    fn curr_precedence(&self) -> PrecedenceLevel {
        self.current_token
            .as_ref()
            .map(PrecedenceLevel::by)
            .unwrap_or(PrecedenceLevel::Lowest)
    }
}

#[cfg(test)]
mod test {
    use crate::ast::{ExpressionNode, Node, StatementNode};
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
            assert_eq!("return;", &node.to_string());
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
        assert_eq!("-42", &node.to_string());
        match &node {
            StatementNode::Expression(Some(ExpressionNode::Integer(Token::Int(value)))) => {
                assert_eq!(*value, -42)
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
        assert_eq!("-2.45", &node.to_string());
        match &node {
            StatementNode::Expression(Some(ExpressionNode::Double(Token::Double(value)))) => {
                assert_eq!(*value, -2.45)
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
            StatementNode::Expression(Some(ExpressionNode::Identifier(Token::Ident(literal)))) => {
                assert_eq!(literal, "foobar")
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
            StatementNode::Expression(Some(ExpressionNode::Bang(b))) => {
                assert_eq!(b.to_string(), "foobar");

                match b.as_ref() {
                    ExpressionNode::Identifier(Token::Ident(literal)) => {
                        assert_eq!(literal, "foobar")
                    }
                    _ => panic!(),
                }
            }
            _ => panic!(),
        }
    }

    #[test]
    fn test_infix_expressions() {
        let input = r#"
        1 + 2 * 3;
        4 + 5 * 6;
        -a * b;
        !a;
        a + b + c;
        a + b - c;
        a * b * c;
        a * b / c;
        a + b / c;
        a + b * c + d / e - f;
        5 > 4 == 3 < 4;
        5 < 4 != 3 > 4;
        3 + 4 * 5 == 3 * 1 + 4 * 5;
        5 + 4 * 3
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 14);
        assert_eq!(&statements[0].to_string(), "(1 + (2 * 3))");
        assert_eq!(&statements[1].to_string(), "(4 + (5 * 6))");
        assert_eq!(&statements[2].to_string(), "((-1 * a) * b)");
        assert_eq!(&statements[3].to_string(), "!(a)");
        assert_eq!(&statements[4].to_string(), "((a + b) + c)");
        assert_eq!(&statements[5].to_string(), "((a + b) - c)");
        assert_eq!(&statements[6].to_string(), "((a * b) * c)");
        assert_eq!(&statements[7].to_string(), "((a * b) / c)");
        assert_eq!(&statements[8].to_string(), "(a + (b / c))");
        assert_eq!(&statements[9].to_string(), "(((a + (b * c)) + (d / e)) - f)");
        assert_eq!(&statements[10].to_string(), "((5 > 4) == (3 < 4))");
        assert_eq!(&statements[11].to_string(), "((5 < 4) != (3 > 4))");
        assert_eq!(&statements[12].to_string(), "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))");
        assert_eq!(&statements[13].to_string(), "(5 + (4 * 3))");
    }

    fn test_let_statement(expected: &str, actual: &StatementNode) {
        match actual {
            StatementNode::Let(Token::Ident(actual), _) => assert_eq!(expected, actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
    }
}
