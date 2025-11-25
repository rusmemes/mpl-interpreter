use crate::token::Token;
use std::fmt::{Debug};

pub trait Node {
    fn to_string(&self) -> String;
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
    pub identifier: Identifier,
    pub value: Option<ExpressionNode>,
}

#[derive(Debug)]
pub struct ReturnStatement {
    pub value: Option<ExpressionNode>,
}

#[derive(Debug)]
pub struct ExpressionStatement {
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
    fn to_string(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.to_string(),
            StatementNode::Return(stmt) => stmt.to_string(),
            StatementNode::Expression(stmt) => stmt.to_string(),
        }
    }
}

impl Node for ExpressionNode {
    fn to_string(&self) -> String {
        match self {
            ExpressionNode::IdentifierNode(ident) => ident.to_string(),
            ExpressionNode::Integer(integer) => integer.to_string(),
            ExpressionNode::Double(double) => double.to_string(),
            ExpressionNode::Bang(expr) => format!("!{}", expr.to_string()),
        }
    }
}

impl Node for Program {
    fn to_string(&self) -> String {
        let mut string = String::new();

        for x in self.statements.iter() {
            string.push_str(&x.to_string());
        }

        string
    }
}

impl Node for Identifier {
    fn to_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for IntegerLiteral {
    fn to_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for DoubleLiteral {
    fn to_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for LetStatement {
    fn to_string(&self) -> String {
        let mut statement = format!(
            "{} {}",
            Token::Let.literal(),
            self.identifier.to_string()
        );

        if let Some(value) = &self.value {
            statement.push_str(&format!(" = {}", value.to_string()));
        }

        statement.push_str(";");

        statement
    }
}

impl Node for ReturnStatement {
    fn to_string(&self) -> String {
        let mut statement = Token::Return.literal();

        if let Some(value) = &self.value {
            statement.push_str(&format!(" {}", value.to_string()));
        }

        statement.push_str(";");

        statement
    }
}

impl Node for ExpressionStatement {
    fn to_string(&self) -> String {
        if let Some(node) = &self.expression {
            node.to_string()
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
                identifier: Identifier {
                    token: Token::Ident("myVar".to_string()),
                },
                value: Some(ExpressionNode::IdentifierNode(Identifier {
                    token: Token::Ident("anotherVar".to_string()),
                })),
            })],
        };

        assert_eq!(program.to_string(), "let myVar = anotherVar;");
    }
}
