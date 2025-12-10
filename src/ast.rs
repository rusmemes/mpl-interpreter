use crate::token::Token;
use std::fmt::Debug;

pub trait Node {
    fn to_string(&self) -> String;
}

pub struct Program {
    pub statements: Vec<StatementNode>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum StatementNode {
    Let(Token, Option<ExpressionNode>),
    Return(Option<ExpressionNode>),
    Expression(Option<ExpressionNode>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum ExpressionNode {
    Identifier(Token),
    Integer(Token),
    Double(Token),
    Bang(Box<ExpressionNode>),
    Expression(Box<ExpressionNode>, Token, Box<ExpressionNode>),
    Boolean(Token),
    If(
        Box<ExpressionNode>,
        Vec<StatementNode>,
        Option<Vec<StatementNode>>,
    ),
    Function(Vec<Token>, Vec<StatementNode>),
    Call(Box<ExpressionNode>, Vec<ExpressionNode>),
}

impl Node for StatementNode {
    fn to_string(&self) -> String {
        match self {
            StatementNode::Let(identifier, expression) => {
                let mut statement = format!("{} {}", Token::Let.literal(), identifier.literal());

                if let Some(value) = expression {
                    statement.push_str(&format!(" = {}", value.to_string()));
                }

                statement.push_str(";");

                statement
            }
            StatementNode::Return(expression) => {
                let mut statement = Token::Return.literal();

                if let Some(value) = expression {
                    statement.push_str(&format!(" {}", value.to_string()));
                }

                statement.push_str(";");

                statement
            }
            StatementNode::Expression(expression) => {
                if let Some(node) = expression {
                    node.to_string()
                } else {
                    String::new()
                }
            }
        }
    }
}

impl Node for ExpressionNode {
    fn to_string(&self) -> String {
        match self {
            ExpressionNode::Function(params, statements) => {
                let mut output = String::from("fn(");
                let x = params.iter().map(Token::literal).collect::<Vec<_>>();
                output.push_str(x.join(", ").as_str());
                output.push_str(") { ");

                for statement in statements {
                    output.push_str(&statement.to_string());
                    output.push_str(" ");
                }

                output.push_str("}");
                output
            }
            ExpressionNode::Call(function, arguments) => {
                let mut output = function.to_string();

                output.push_str("(");
                if !arguments.is_empty() {
                    for argument in arguments {
                        output.push_str(&argument.to_string());
                        output.push_str(", ");
                    }
                    output.pop();
                    output.pop();
                }
                output.push_str(")");

                output
            }
            ExpressionNode::Identifier(ident) => ident.literal(),
            ExpressionNode::Integer(integer) => integer.literal(),
            ExpressionNode::Double(double) => double.literal(),
            ExpressionNode::Bang(expr) => format!("!({})", expr.to_string()),
            ExpressionNode::Expression(left, operand, right) => format!(
                "({} {} {})",
                left.to_string(),
                operand.literal(),
                right.to_string()
            ),
            ExpressionNode::Boolean(boolean) => boolean.literal(),
            ExpressionNode::If(condition, if_statements, else_statements) => {
                let mut output = String::from("if ");
                output.push_str(&condition.to_string());
                output.push_str(" { ");

                for statement in if_statements {
                    output.push_str(&statement.to_string());
                    output.push_str(" ");
                }

                output.push_str("}");

                if let Some(else_statements) = else_statements {
                    output.push_str(" else { ");
                    for else_statement in else_statements {
                        output.push_str(&else_statement.to_string());
                        output.push_str(" ");
                    }
                    output.push_str("}");
                }

                output
            }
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

#[cfg(test)]
mod test {
    use crate::ast::{ExpressionNode, Node, Program, StatementNode};
    use crate::token::Token;

    #[test]
    fn test_print_string() {
        let program = Program {
            statements: vec![StatementNode::Let(
                Token::Ident("myVar".to_string()),
                Some(ExpressionNode::Identifier(Token::Ident(
                    "anotherVar".to_string(),
                ))),
            )],
        };

        assert_eq!(program.to_string(), "let myVar = anotherVar;");
    }
}
