use crate::ast::{ExpressionNode, Program, StatementNode};
use crate::object::Object;
use crate::token::Token;

pub struct Evaluator {}

impl Evaluator {

    pub fn new() -> Self {
        Self {}
    }

    pub fn eval(&self, program: Program) -> Result<Object, String> {
        let mut result = Object::Null;

        for stmt in program.statements {
            result = self.eval_statement(stmt)?;
        }

        Ok(result)
    }

    fn eval_statement(&self, stmt: StatementNode) -> Result<Object, String> {
        match stmt {
            StatementNode::Expression(expr) => self.eval_expression(expr),
            _ => Err("Not implemented".to_string()),
        }
    }

    fn eval_expression(&self, expression_node: Option<ExpressionNode>) -> Result<Object, String> {
        if let Some(expression) = expression_node {
            match expression {
                ExpressionNode::Expression(left, token, right) => {
                    match token {
                        Token::Plus => todo!(),
                        Token::Minus => todo!(),
                        Token::Asterisk => todo!(),
                        Token::Slash => todo!(),
                        Token::Lt => todo!(),
                        Token::Gt => todo!(),
                        Token::Eq => todo!(),
                        Token::NotEq => todo!(),
                        other => Err(format!("Unexpected operand for infix expression: {:?}", other)),
                    }
                },
                ExpressionNode::Integer(Token::Int(int)) => Ok(Object::Integer(int)),
                ExpressionNode::Double(Token::Double(double)) => Ok(Object::Double(double)),
                ExpressionNode::Boolean(Token::True) => Ok(Object::Boolean(true)),
                ExpressionNode::Boolean(Token::False) => Ok(Object::Boolean(false)),
                ExpressionNode::Bang(b) => {
                    match self.eval_expression(Some(*b))? {
                        Object::Boolean(boolean) => Ok(Object::Boolean(!boolean)),
                        other => Err(format!("Non boolean result in bang expression: {:?}", other.to_string())),
                    }
                },
                _ => Err(format!("Not implemented: {:?}", expression)),
            }
        } else {
            Err("Expression Not Found".to_string())
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    #[test]
    fn test_eval_integer_expression() {
        let cases = vec![("5", 5), ("10", 10)];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_integer_object(evaluated, expected);
        }
    }

    #[test]
    fn test_eval_boolean_expression() {
        let cases = vec![("true", true), ("false", false)];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_boolean_object(evaluated, expected);
        }
    }

    #[test]
    fn test_eval_bang_expression() {
        let cases = vec![("!true", false), ("!false", true), ("!!true", true), ("!!false", false)];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_boolean_object(evaluated, expected);
        }
    }

    fn test_integer_object(object: Object, expected: i64) {
        match object {
            Object::Integer(int) => assert_eq!(int, expected),
            other => panic!("unexpected type of object {other}")
        }
    }

    fn test_boolean_object(object: Object, expected: bool) {
        match object {
            Object::Boolean(bool) => assert_eq!(bool, expected),
            other => panic!("unexpected type of object {other}")
        }
    }

    fn test_eval(exp: &str) -> Result<Object, String> {
        let lexer = Lexer::new(exp);
        let mut parser = Parser::new(lexer).unwrap();
        let program = parser.parse().unwrap();

        Evaluator::new().eval(program)
    }
}
