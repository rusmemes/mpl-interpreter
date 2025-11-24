use crate::token::Token;

pub trait Node {
    fn token_literal(&self) -> String;
    fn print_string(&self) -> String;
}

pub struct Program {
    pub statements: Vec<StatementNode>,
}

#[derive(Debug)]
pub enum StatementNode {
    Let(LetStatement),
    Return(ReturnStatement),
    Expression(ExpressionStatement),
}

#[derive(Debug)]
pub struct LetStatement {
    pub token: Token,
    pub identifier: Identifier,
    pub value: Option<ExpressionNode>,
}

#[derive(Debug)]
pub struct ReturnStatement {
    pub token: Token,
    pub value: Option<ExpressionNode>,
}

#[derive(Debug)]
pub struct ExpressionStatement {
    pub token: Token,
    pub expression: Option<ExpressionNode>,
}

#[derive(Debug)]
pub struct Identifier {
    pub token: Token,
}

#[derive(Debug)]
pub struct IntegerLiteral {
    pub token: Token,
}

#[derive(Debug)]
pub struct DoubleLiteral {
    pub token: Token,
}

#[derive(Debug)]
pub enum ExpressionNode {
    IdentifierNode(Identifier),
    Integer(IntegerLiteral),
    Double(DoubleLiteral),
    Bang(Box<ExpressionNode>),
}

impl Node for StatementNode {
    fn token_literal(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.token_literal(),
            StatementNode::Return(stmt) => stmt.token_literal(),
            StatementNode::Expression(stmt) => stmt.token_literal(),
        }
    }

    fn print_string(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.print_string(),
            StatementNode::Return(stmt) => stmt.print_string(),
            StatementNode::Expression(stmt) => stmt.print_string(),
        }
    }
}

impl Node for ExpressionNode {
    fn token_literal(&self) -> String {
        match self {
            ExpressionNode::IdentifierNode(ident) => ident.token_literal(),
            ExpressionNode::Integer(integer) => integer.token_literal(),
            ExpressionNode::Double(double) => double.token_literal(),
            ExpressionNode::Bang(_) => "!".to_string(),
        }
    }

    fn print_string(&self) -> String {
        match self {
            ExpressionNode::IdentifierNode(ident) => ident.print_string(),
            ExpressionNode::Integer(integer) => integer.print_string(),
            ExpressionNode::Double(double) => double.print_string(),
            ExpressionNode::Bang(expr) => format!("!{}", expr.print_string()),
        }
    }
}

impl Node for Program {
    fn token_literal(&self) -> String {
        if self.statements.is_empty() {
            String::new()
        } else {
            match &self.statements[0] {
                StatementNode::Let(stmt) => stmt.token_literal(),
                StatementNode::Return(stmt) => stmt.token_literal(),
                StatementNode::Expression(stmt) => stmt.token_literal(),
            }
        }
    }

    fn print_string(&self) -> String {
        let mut string = String::new();

        for x in self.statements.iter() {
            string.push_str(&x.print_string());
        }

        string
    }
}

impl Node for Identifier {
    fn token_literal(&self) -> String {
        self.token.literal()
    }

    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for IntegerLiteral {
    fn token_literal(&self) -> String {
        self.token.literal()
    }
    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for DoubleLiteral {
    fn token_literal(&self) -> String {
        self.token.literal()
    }
    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for LetStatement {
    fn token_literal(&self) -> String {
        self.token.literal()
    }

    fn print_string(&self) -> String {
        let mut statement = format!(
            "{} {}",
            self.token_literal(),
            self.identifier.print_string()
        );

        if let Some(value) = &self.value {
            statement.push_str(&format!(" = {}", value.print_string()));
        }

        statement.push_str(";");

        statement
    }
}

impl Node for ReturnStatement {
    fn token_literal(&self) -> String {
        self.token.literal()
    }

    fn print_string(&self) -> String {
        let mut statement = self.token_literal();

        if let Some(value) = &self.value {
            statement.push_str(&format!(" {}", value.print_string()));
        }

        statement.push_str(";");

        statement
    }
}

impl Node for ExpressionStatement {
    fn token_literal(&self) -> String {
        self.token.literal()
    }

    fn print_string(&self) -> String {
        if let Some(node) = &self.expression {
            node.print_string()
        } else {
            String::new()
        }
    }
}

#[cfg(test)]
mod test {
    use crate::ast::{ExpressionNode, Identifier, LetStatement, Node, Program, StatementNode};
    use crate::token::Token;

    #[test]
    fn test_print_string() {
        let program = Program {
            statements: vec![StatementNode::Let(LetStatement {
                token: Token::Let,
                identifier: Identifier {
                    token: Token::Ident("myVar".to_string()),
                },
                value: Some(ExpressionNode::IdentifierNode(Identifier {
                    token: Token::Ident("anotherVar".to_string()),
                })),
            })],
        };

        assert_eq!(program.print_string(), "let myVar = anotherVar;");
    }
}
