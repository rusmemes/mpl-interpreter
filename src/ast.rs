use crate::token::Token;

pub trait Node {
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

    fn print_string(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.print_string(),
            StatementNode::Return(stmt) => stmt.print_string(),
            StatementNode::Expression(stmt) => stmt.print_string(),
        }
    }
}

impl Node for ExpressionNode {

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

    fn print_string(&self) -> String {
        let mut string = String::new();

        for x in self.statements.iter() {
            string.push_str(&x.print_string());
        }

        string
    }
}

impl Node for Identifier {

    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for IntegerLiteral {

    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for DoubleLiteral {

    fn print_string(&self) -> String {
        self.token.literal()
    }
}

impl Node for LetStatement {

    fn print_string(&self) -> String {
        let mut statement = format!(
            "{} {}",
            Token::Let.literal(),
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

    fn print_string(&self) -> String {
        let mut statement = Token::Return.literal();

        if let Some(value) = &self.value {
            statement.push_str(&format!(" {}", value.print_string()));
        }

        statement.push_str(";");

        statement
    }
}

impl Node for ExpressionStatement {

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
