use crate::ast::{ExpressionNode, Program, StatementNode};
use crate::lexer::Lexer;
use crate::token::Token;

#[derive(Clone, Copy)]
enum PrecedenceLevel {
    Lowest = 0,
    Equals = 1,
    LessGreater = 2,
    Sum = 3,
    Product = 4,
    Prefix = 5,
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

pub struct Parser {
    lexer: Lexer,
    current_token: Option<Token>,
    peek_token: Option<Token>,
}

impl Parser {
    pub fn new(mut lexer: Lexer) -> Result<Parser, String> {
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

    pub fn parse(&mut self) -> Result<Program, String> {
        let mut statements = vec![];

        while !self.curr_token_is(&Token::Eof) {
            if self.curr_token_is(&Token::RBrace) {
                self.next_tokens()?;
                continue;
            }
            statements.push(self.parse_statement()?);
        }

        Ok(Program { statements })
    }

    fn parse_statement(&mut self) -> Result<StatementNode, String> {
        let res = match &self.current_token {
            None => Err("curr token is absent".to_string()),
            Some(token) => match token {
                Token::Let => self.parse_let_statement(),
                Token::Return => self.parse_return_statement(),
                _ => self.parse_expression_statement(),
            },
        };

        while let None = self.current_token
            && !self.peek_token_is(&Token::RBrace)
        {
            self.next_tokens()?;
        }

        if self.peek_token_is(&Token::RBrace) {
            self.next_tokens()?;
        } else {
            while self.curr_token_is(&Token::Semicolon) || (self.peek_token_is(&Token::Semicolon) && self.curr_token_is(&Token::RParen)) {
                self.next_tokens()?;
            }
        }

        res
    }

    fn parse_expression_statement(&mut self) -> Result<StatementNode, String> {
        Ok(StatementNode::Expression(Some(
            self.parse_expression(PrecedenceLevel::Lowest)?,
        )))
    }

    /**
     * Ask ChatGPT about the Pratt Parser algorithm
     */
    fn parse_expression(
        &mut self,
        precedence_level: PrecedenceLevel,
    ) -> Result<ExpressionNode, String> {
        let mut left = match &self.current_token.as_ref().unwrap() {
            Token::Ident(_) => self.just_token_wrapper(ExpressionNode::Identifier),
            Token::Int(_) => self.just_token_wrapper(ExpressionNode::Integer),
            Token::Double(_) => self.just_token_wrapper(ExpressionNode::Double),
            Token::Bang => self.parse_bang_expr(),
            Token::Minus => self.parse_minus_expr(),
            Token::False => Ok(ExpressionNode::Boolean(self.current_token.take().unwrap())),
            Token::True => Ok(ExpressionNode::Boolean(self.current_token.take().unwrap())),
            Token::LParen => self.parse_grouped_expression(),
            Token::If => self.parse_if_expression(),
            Token::Function => self.parse_function(),
            other => {
                if self.curr_token_is(&Token::Semicolon) {
                    self.next_tokens()?;
                    self.parse_expression(precedence_level)
                } else {
                    Err(format!("Unexpected current token: {:?}", other))
                }
            },
        }?;

        let call = match &left {
            ExpressionNode::Identifier(_) => {
                let res = self.peek_token_is(&Token::LParen);
                if res {
                    self.next_tokens()?;
                }
                res
            }
            ExpressionNode::Function(_, _) => self.curr_token_is(&Token::LParen),
            ExpressionNode::Call(_, _) => self.curr_token_is(&Token::LParen),
            _ => false,
        };

        if call {
            left = self.parse_call_expression(left)?;
        }

        while !self.peek_token_is(&Token::Semicolon)
            && (precedence_level as u8) < (self.peek_precedence() as u8)
        {
            left = self.parse_infix_expression(left)?;
        }

        if call && self.curr_token_is(&Token::RParen) {
            self.next_tokens()?;
        }

        if self.curr_token_is(&Token::RParen) && self.peek_token_is(&Token::Eof) {
            self.next_tokens()?;
        }

        Ok(left)
    }

    fn parse_function(&mut self) -> Result<ExpressionNode, String> {
        if self.peek_token_is(&Token::LParen) {
            self.next_tokens()?;
        } else {
            return Err("Left parentheses is expected after the fn".to_string());
        }

        let mut params: Vec<Token> = vec![];
        if self.peek_token_is(&Token::RParen) {
            self.next_tokens()?;
            if !self.peek_token_is(&Token::LBrace) {
                return Err(
                    "Left parentheses is expected after a function parameters definition"
                        .to_string(),
                );
            } else {
                self.next_tokens()?;
            }
        } else {
            while !self.peek_token_is(&Token::RParen) && !self.peek_token_is(&Token::Eof) {
                self.next_tokens()?;
                if let Some(Token::Ident(_)) = self.current_token.as_ref() {
                    params.push(self.current_token.take().unwrap());
                    if self.peek_token_is(&Token::Comma) {
                        self.next_tokens()?;
                        self.next_tokens()?;
                    }
                }
            }

            if let Some(Token::Ident(_)) = self.current_token.as_ref() {
                params.push(self.current_token.take().unwrap());
                if self.peek_token_is(&Token::RParen) {
                    self.next_tokens()?;
                    self.next_tokens()?;
                } else {
                    return Err(
                        "Left parentheses is expected after the last function parameter"
                            .to_string(),
                    );
                }
            } else if self.peek_token_is(&Token::RParen) {
                self.next_tokens()?;
                self.next_tokens()?;
            }
        }

        self.next_tokens()?;

        let res = Ok(ExpressionNode::Function(
            params,
            self.parse_block_statements()?,
        ));

        if self.curr_token_is(&Token::RBrace) {
            self.next_tokens()?;
        }

        res
    }

    fn parse_call_expression(
        &mut self,
        function: ExpressionNode,
    ) -> Result<ExpressionNode, String> {
        if self.peek_token_is(&Token::RParen) {
            self.next_tokens()?;
            self.next_tokens()?;
            Ok(ExpressionNode::Call(Box::new(function), vec![]))
        } else {
            self.next_tokens()?;
            let args = self.parse_call_arguments()?;
            if self.peek_token_is(&Token::RParen) {
                self.next_tokens()?;
            }
            Ok(ExpressionNode::Call(Box::new(function), args))
        }
    }

    fn parse_call_arguments(&mut self) -> Result<Vec<ExpressionNode>, String> {
        let mut args = vec![self.parse_expression(PrecedenceLevel::Lowest)?];
        while self.curr_token_is(&Token::Comma)
            || (self.current_token == None && self.peek_token_is(&Token::Comma))
        {
            if self.curr_token_is(&Token::Comma) {
                self.next_tokens()?;
            } else if self.current_token == None && self.peek_token_is(&Token::Comma) {
                self.next_tokens()?;
                self.next_tokens()?;
            }
            args.push(self.parse_expression(PrecedenceLevel::Lowest)?);
        }
        Ok(args)
    }

    fn parse_if_expression(&mut self) -> Result<ExpressionNode, String> {
        self.next_tokens()?;
        let condition = self.parse_expression(PrecedenceLevel::Lowest)?;

        if self.peek_token_is(&Token::LBrace) {
            self.next_tokens()?;
            self.next_tokens()?;
        } else {
            return Err(format!(
                "Left Brace is expected instead of {:?}",
                self.peek_token.as_ref().unwrap()
            ));
        }

        let consequences = self.parse_block_statements()?;

        self.next_tokens()?;

        let mut alternatives = None;

        if self.curr_token_is(&Token::Else) {
            if self.peek_token_is(&Token::LBrace) {
                self.next_tokens()?;
                self.next_tokens()?;
                if self.curr_token_is(&Token::If) {
                    let expression_node = self.parse_expression(PrecedenceLevel::Lowest)?;
                    alternatives = Some(vec![StatementNode::Expression(Some(expression_node))])
                } else {
                    alternatives = Some(self.parse_block_statements()?);
                    self.next_tokens()?;
                }
            } else if self.peek_token_is(&Token::If) {
                self.next_tokens()?;
                let expression_node = self.parse_expression(PrecedenceLevel::Lowest)?;
                alternatives = Some(vec![StatementNode::Expression(Some(expression_node))])
            } else {
                return Err(format!(
                    "Unexpected token after 'else' {:?}",
                    self.peek_token.as_ref().unwrap()
                ));
            }
        }

        Ok(ExpressionNode::If(
            Box::new(condition),
            consequences,
            alternatives,
        ))
    }

    fn parse_block_statements(&mut self) -> Result<Vec<StatementNode>, String> {
        let mut block_statements = vec![];

        while !self.curr_token_is(&Token::RBrace) && !self.curr_token_is(&Token::Eof) {
            block_statements.push(self.parse_statement()?);
        }

        if self.curr_token_is(&Token::Eof) {
            if block_statements.is_empty() {
                return Err("Unexpected EOF".to_string());
            }
        }

        Ok(block_statements)
    }

    fn parse_grouped_expression(&mut self) -> Result<ExpressionNode, String> {
        self.next_tokens()?;

        let expression_node = self.parse_expression(PrecedenceLevel::Lowest)?;

        if self.peek_token_is(&Token::RParen) {
            self.next_tokens()?;
        } else {
            return Err("missing ')'".to_string());
        }

        Ok(expression_node)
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

    fn parse_minus_expr(&mut self) -> Result<ExpressionNode, String> {
        self.next_tokens()?;
        let expr = self.parse_expression(PrecedenceLevel::Prefix)?;

        match expr {
            ExpressionNode::Integer(Token::Int(value)) => {
                Ok(ExpressionNode::Integer(Token::Int(-value)))
            }
            ExpressionNode::Double(Token::Double(value)) => {
                Ok(ExpressionNode::Double(Token::Double(-value)))
            }
            other => Ok(ExpressionNode::Expression(
                Box::new(ExpressionNode::Integer(Token::Int(0))),
                Token::Minus,
                Box::new(other),
            )),
        }
    }

    fn parse_let_statement(&mut self) -> Result<StatementNode, String> {
        if let Some(Token::Ident(_)) = &self.peek_token {
            let identifier = self.peek_token.take().unwrap();

            self.next_tokens()?;
            if let Some(Token::Assign) = &self.peek_token {
                self.next_tokens()?;
                self.next_tokens()?;

                Ok(StatementNode::Let(
                    identifier,
                    Some(self.parse_expression(PrecedenceLevel::Lowest)?),
                ))
            } else {
                Err(format!("Unexpected peek token: {:?}", self.peek_token))
            }
        } else {
            Err(format!("Unexpected peek token: {:?}", self.peek_token))
        }
    }

    fn parse_return_statement(&mut self) -> Result<StatementNode, String> {
        self.next_tokens()?;
        Ok(StatementNode::Return(Some(
            self.parse_expression(PrecedenceLevel::Lowest)?,
        )))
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
    fn minus_grouped_expressions() {
        let input = r#"
        -(1+2);
        -(1+2)
        "#;
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse();
        assert!(program.is_ok());
        assert_eq!(program.unwrap().statements.len(), 2);
    }

    #[test]
    fn nested_function_body_eats_rbrace() {
        let input = "let f = fn(x) { fn(y) { y } };";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse();
        assert!(program.is_ok());
    }

    #[test]
    fn if_then_with_fn_breaks_else() {
        let input = "if true { fn(x) { x } } else { 1 }";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse();
        assert!(program.is_ok());
    }

    #[test]
    fn minus_before_call_breaks_call_binding() {
        let input = "let a = -foo(1)";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse();
        assert!(program.is_ok());
    }

    #[test]
    fn nested_blocks_with_inner_fn() {
        let input = "fn(x){ if true { fn(y){ y } } }";
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse();
        assert!(program.is_ok());
    }

    #[test]
    fn test_call_expression() {
        let input = r#"
        f(x,1,another_func(2 + 2 * 2) +3 / 4);
        f();
        f(x);
        let one = fn(){ return 1; }();
        let one = fn(x){ return x; }(1)
        "#;
        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 5);
        assert_eq!(&statements[0].to_string(), "f(x, 1, (another_func((2 + (2 * 2))) + (3 / 4)))");
        assert_eq!(&statements[1].to_string(), "f()");
        assert_eq!(&statements[2].to_string(), "f(x)");
        assert_eq!(&statements[3].to_string(), "let one = fn() { return 1; }();");
        assert_eq!(&statements[4].to_string(), "let one = fn(x) { return x; }(1);");
    }

    #[test]
    fn test_function_expression_returning_function_literal() {
        let input = r#"
        let f1 = fn(x) { fn(y) { x + y }; };
        let f2 = f1(1);
        f2(2);
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 3);
        assert_eq!(&statements[0].to_string(), "let f1 = fn(x) { fn(y) { (x + y) } };");
        assert_eq!(&statements[1].to_string(), "let f2 = f1(1);");
        assert_eq!(&statements[2].to_string(), "f2(2)");
    }

    #[test]
    fn test_function_expression_returning_function_literal2() {
        let input = r#"
        let f1 = fn(x) { fn(y) { x + y } };
        let f2 = f1(1);
        f2(2);
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 3);
        assert_eq!(&statements[0].to_string(), "let f1 = fn(x) { fn(y) { (x + y) } };");
        assert_eq!(&statements[1].to_string(), "let f2 = f1(1);");
        assert_eq!(&statements[2].to_string(), "f2(2)");
    }

    #[test]
    fn test_function_expressions2() {
        let input = r#"
        if x < y { return -5; } else { if x > y { return 6; } else { return 7; } }
        if x < y { return -2 / (1 + 3); } else { return true; }
        a;
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 3);
        assert_eq!(&statements[0].to_string(), "if (x < y) { return -5; } else { if (x > y) { return 6; } else { return 7; } }");
        assert_eq!(&statements[1].to_string(), "if (x < y) { return (-2 / (1 + 3)); } else { return true; }");
        assert_eq!(&statements[2].to_string(), "a");
    }

    #[test]
    fn test_function_expressions() {
        let input = r#"
        let add = fn(x, y) { return x + y; };
        let get_one = fn() { return 1; };
        fn (arg) { arg };
        let f = fn() {
            if x < y { true } else { false }
            if x < y { return -1; }
            if x < y { return -2; } else if x > y { return 3; } else { return 4; }
            if x < y { return -2 / (1 + 3); } else { return true; }
        };
        if x < y { return -5; } else { if x > y { return 6; } else { return 7; } }
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 5);

        if let StatementNode::Let(ident, Some(ex)) = &statements[0] {
            assert_eq!("add", ident.literal());
            assert_eq!("fn(x, y) { return (x + y); }", ex.to_string());
        } else {
            panic!("Expected to be a Let");
        }
        if let StatementNode::Let(ident, Some(ex)) = &statements[1] {
            assert_eq!("get_one", ident.literal());
            assert_eq!("fn() { return 1; }", ex.to_string());
        } else {
            panic!("Expected to be a Let");
        }
        if let StatementNode::Expression(Some(ex)) = &statements[2] {
            assert_eq!("fn(arg) { arg }", ex.to_string());
        } else {
            panic!("Expected to be a Expression");
        }
        if let StatementNode::Let(ident, Some(ex)) = &statements[3] {
            assert_eq!("f", ident.literal());
            assert_eq!(
                "fn() { if (x < y) { true } else { false } if (x < y) { return -1; } if (x < y) { return -2; } else { if (x > y) { return 3; } else { return 4; } } if (x < y) { return (-2 / (1 + 3)); } else { return true; } }",
                ex.to_string()
            );
        } else {
            panic!("Expected to be a Let");
        }
    }
    #[test]
    fn test_if_expressions() {
        let input = r#"
        if x < y { true } else { false };
        if x < y { return -1; };
        if x < y { return -2; } else if x > y { return 3; } else { return 4; };
        if x < y { return -5; } else { if x > y { return 6; } else { return 7; } };
        if x < y { return -2 / (1 + 3); } else { return true; };
        "#;

        let lexer = Lexer::new(input);
        let parser = Parser::new(lexer);
        let program = parser.unwrap().parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 5);

        let statement = &statements[0];
        if let StatementNode::Expression(Some(exp)) = statement {
            assert_eq!("if (x < y) { true } else { false }", exp.to_string());
        } else {
            panic!("Expected to be a Expression");
        }
        let statement = &statements[1];
        if let StatementNode::Expression(Some(exp)) = statement {
            assert_eq!("if (x < y) { return -1; }", exp.to_string());
        } else {
            panic!("Expected to be a Expression");
        }
        let statement = &statements[2];
        if let StatementNode::Expression(Some(exp)) = statement {
            assert_eq!(
                "if (x < y) { return -2; } else { if (x > y) { return 3; } else { return 4; } }",
                exp.to_string()
            );
        } else {
            panic!("Expected to be a Expression");
        }
        let statement = &statements[3];
        if let StatementNode::Expression(Some(exp)) = statement {
            assert_eq!(
                "if (x < y) { return -5; } else { if (x > y) { return 6; } else { return 7; } }",
                exp.to_string()
            );
        } else {
            panic!("Expected to be a Expression");
        }
        let statement = &statements[4];
        if let StatementNode::Expression(Some(exp)) = statement {
            assert_eq!(
                "if (x < y) { return (-2 / (1 + 3)); } else { return true; }",
                exp.to_string()
            );
        } else {
            panic!("Expected to be a Expression");
        }
    }

    #[test]
    fn test_identifier_expressions() {
        let input = "let x = 1; let y = x + 1; x;";
        let lexer = Lexer::new(input);
        let parser = Parser::new(lexer);
        let program = parser.unwrap().parse().unwrap();
        let statements = program.statements;
        assert_eq!(statements.len(), 3);
    }

    #[test]
    fn test_let_statements() {
        let input = r#"
        let x = 5;
        let y= 10;
        let foobar = -838383;
        let bool = true;
        let bool = false;
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 5);

        match &statements[0] {
            StatementNode::Let(
                Token::Ident(actual),
                Some(ExpressionNode::Integer(Token::Int(5))),
            ) => assert_eq!("x", actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
        match &statements[1] {
            StatementNode::Let(
                Token::Ident(actual),
                Some(ExpressionNode::Integer(Token::Int(10))),
            ) => assert_eq!("y", actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
        match &statements[2] {
            StatementNode::Let(
                Token::Ident(actual),
                Some(ExpressionNode::Integer(Token::Int(-838383))),
            ) => assert_eq!("foobar", actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
        match &statements[3] {
            StatementNode::Let(
                Token::Ident(actual),
                Some(ExpressionNode::Boolean(Token::True)),
            ) => assert_eq!("bool", actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
        match &statements[4] {
            StatementNode::Let(
                Token::Ident(actual),
                Some(ExpressionNode::Boolean(Token::False)),
            ) => assert_eq!("bool", actual),
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }
    }

    #[test]
    fn test_return_statements() {
        let input = r#"
        return 42;
        return 1+2;
        return -a;
        return true;
        return false;
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 5);

        match &statements[0] {
            StatementNode::Return(Some(ExpressionNode::Integer(Token::Int(value)))) => {
                assert_eq!(42, *value)
            }
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }

        match &statements[1] {
            StatementNode::Return(Some(ExpressionNode::Expression(left, Token::Plus, right))) => {
                match left.as_ref() {
                    ExpressionNode::Integer(Token::Int(value)) => assert_eq!(1, *value),
                    other => panic!("expected Integer but got {:?}", other),
                }
                match right.as_ref() {
                    ExpressionNode::Integer(Token::Int(value)) => assert_eq!(2, *value),
                    other => panic!("expected Integer but got {:?}", other),
                }
            }
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }

        match &statements[2] {
            StatementNode::Return(Some(ExpressionNode::Expression(left, Token::Minus, right))) => {
                match left.as_ref() {
                    ExpressionNode::Integer(Token::Int(value)) => assert_eq!(0, *value),
                    other => panic!("expected Integer but got {:?}", other),
                }
                match right.as_ref() {
                    ExpressionNode::Identifier(Token::Ident(value)) => assert_eq!("a", value),
                    other => panic!("expected Identifier but got {:?}", other),
                }
            }
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }

        match &statements[3] {
            StatementNode::Return(Some(ExpressionNode::Boolean(Token::True))) => {}
            other => panic!("expected StatementNode::Let but got {:?}", other),
        }

        match &statements[4] {
            StatementNode::Return(Some(ExpressionNode::Boolean(Token::False))) => {}
            other => panic!("expected StatementNode::Let but got {:?}", other),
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
        (5 + 4) * 3;
        1 + (2 + 3) + 4;
        2 / (5 + 5);
        !(true == true);
        -(5 + 5);
        "#;

        let lexer = Lexer::new(input);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();
        let statements = program.statements;

        assert_eq!(statements.len(), 18);
        assert_eq!(&statements[0].to_string(), "(1 + (2 * 3))");
        assert_eq!(&statements[1].to_string(), "(4 + (5 * 6))");
        assert_eq!(&statements[2].to_string(), "((0 - a) * b)");
        assert_eq!(&statements[3].to_string(), "!(a)");
        assert_eq!(&statements[4].to_string(), "((a + b) + c)");
        assert_eq!(&statements[5].to_string(), "((a + b) - c)");
        assert_eq!(&statements[6].to_string(), "((a * b) * c)");
        assert_eq!(&statements[7].to_string(), "((a * b) / c)");
        assert_eq!(&statements[8].to_string(), "(a + (b / c))");
        assert_eq!(
            &statements[9].to_string(),
            "(((a + (b * c)) + (d / e)) - f)"
        );
        assert_eq!(&statements[10].to_string(), "((5 > 4) == (3 < 4))");
        assert_eq!(&statements[11].to_string(), "((5 < 4) != (3 > 4))");
        assert_eq!(
            &statements[12].to_string(),
            "((3 + (4 * 5)) == ((3 * 1) + (4 * 5)))"
        );
        assert_eq!(&statements[13].to_string(), "((5 + 4) * 3)");
        assert_eq!(&statements[14].to_string(), "((1 + (2 + 3)) + 4)");
        assert_eq!(&statements[15].to_string(), "(2 / (5 + 5))");
        assert_eq!(&statements[16].to_string(), "!((true == true))");
        assert_eq!(&statements[17].to_string(), "(0 - (5 + 5))");
    }
}
