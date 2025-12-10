use crate::ast::{ExpressionNode, Program, StatementNode};
use crate::object::{Environment, Object};
use crate::token::Token;
use std::cell::RefCell;
use std::rc::Rc;

pub struct Evaluator {
    env: Rc<RefCell<Environment>>,
}

impl Evaluator {
    pub fn new() -> Self {
        Self {
            env: Rc::new(RefCell::new(Environment::new())),
        }
    }

    pub fn eval(&self, program: Program) -> Result<Object, String> {
        let mut result = Object::Null;

        for stmt in program.statements {
            result = self.eval_statement(stmt)?;
            if let Object::Return(b) = result {
                return Ok(*b);
            }
        }

        Ok(result)
    }

    fn eval_statement(&self, stmt: StatementNode) -> Result<Object, String> {
        match stmt {
            StatementNode::Expression(expr) => self.eval_expression(expr),
            StatementNode::Return(expr) => {
                Ok(Object::Return(Box::new(self.eval_expression(expr)?)))
            }
            StatementNode::Let(token, expr) => self.eval_let_statement(token, expr),
        }
    }

    fn eval_let_statement(
        &self,
        token: Token,
        expr: Option<ExpressionNode>,
    ) -> Result<Object, String> {
        match token {
            Token::Ident(identifier) => {
                let object = self.eval_expression(expr)?;
                Ok(self.env.borrow_mut().set(identifier, object))
            },
            other => Err(format!(
                "Unexpected token type for let statement: {:?}",
                other
            )),
        }
    }

    fn eval_expression(&self, expression_node: Option<ExpressionNode>) -> Result<Object, String> {
        if let Some(expression) = expression_node {
            match expression {
                ExpressionNode::Identifier(token) => self.eval_identifier(token),
                ExpressionNode::Expression(left, token, right) => {
                    self.eval_infix_expression(left, token, right)
                }
                ExpressionNode::Integer(Token::Int(int)) => Ok(Object::Integer(int)),
                ExpressionNode::Double(Token::Double(double)) => Ok(Object::Double(double)),
                ExpressionNode::Boolean(Token::True) => Ok(Object::Boolean(true)),
                ExpressionNode::Boolean(Token::False) => Ok(Object::Boolean(false)),
                ExpressionNode::Bang(b) => self.eval_bang_expression(b),
                ExpressionNode::If(condition, consequence, alternative) => {
                    self.eval_if_expression(condition, consequence, alternative)
                }
                ExpressionNode::Function(args, body) => {
                    Ok(Object::Function(ExpressionNode::Function(args, body), self.env.clone()))
                }
                _ => Err(format!("Not implemented: {:?}", expression)),
            }
        } else {
            Err("Expression Not Found".to_string())
        }
    }

    fn eval_identifier(&self, token: Token) -> Result<Object, String> {
        match token {
            Token::Ident(identifier) => self
                .env
                .borrow()
                .get(&identifier)
                .ok_or_else(|| format!("Undefined variable `{}`", identifier)),
            other => Err(format!("Unexpected token type for identifier: {:?}", other)),
        }
    }

    fn eval_if_expression(
        &self,
        condition: Box<ExpressionNode>,
        consequence: Vec<StatementNode>,
        alternative: Option<Vec<StatementNode>>,
    ) -> Result<Object, String> {
        let condition_result = self.eval_expression(Some(*condition))?;
        if let Object::Boolean(res) = &condition_result {
            if *res {
                Ok(self.eval_block_statements(consequence)?)
            } else if let Some(else_blocks) = alternative {
                Ok(self.eval_block_statements(else_blocks)?)
            } else {
                Ok(Object::Null)
            }
        } else {
            Err(format!(
                "Invalid condition expression result: {}",
                condition_result
            ))
        }
    }

    fn eval_block_statements(&self, statements: Vec<StatementNode>) -> Result<Object, String> {
        let mut result = Object::Null;

        for stmt in statements {
            result = self.eval_statement(stmt)?;
            if let Object::Return(_) = result {
                return Ok(result);
            }
        }

        Ok(result)
    }

    fn eval_bang_expression(&self, b: Box<ExpressionNode>) -> Result<Object, String> {
        match self.eval_expression(Some(*b))? {
            Object::Boolean(boolean) => Ok(Object::Boolean(!boolean)),
            other => Err(format!(
                "Non boolean result in bang expression: {:?}",
                other.to_string()
            )),
        }
    }

    fn eval_infix_expression(
        &self,
        left: Box<ExpressionNode>,
        token: Token,
        right: Box<ExpressionNode>,
    ) -> Result<Object, String> {
        match token {
            Token::Plus => self.eval_plus(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Minus => self.eval_minus(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Asterisk => self.eval_multiplication(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Slash => self.eval_division(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Lt => self.eval_lower_than(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Gt => self.eval_greater_than(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::Eq => self.eval_equals(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            Token::NotEq => self.eval_not_equals(
                self.eval_expression(Some(*left))?,
                self.eval_expression(Some(*right))?,
            ),
            other => Err(format!(
                "Unexpected operand for infix expression: {:?}",
                other
            )),
        }
    }

    fn eval_equals(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Boolean(l == r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Boolean((l as f64) == r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Boolean(l == (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Boolean(l == r)),
            (Object::Boolean(l), Object::Boolean(r)) => Ok(Object::Boolean(l == r)),
            (Object::String(l), Object::String(r)) => Ok(Object::Boolean(l == r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} == ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_not_equals(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Boolean(l != r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Boolean((l as f64) != r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Boolean(l != (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Boolean(l != r)),
            (Object::Boolean(l), Object::Boolean(r)) => Ok(Object::Boolean(l != r)),
            (Object::String(l), Object::String(r)) => Ok(Object::Boolean(l != r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} != ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_greater_than(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Boolean(l > r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Boolean((l as f64) > r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Boolean(l > (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Boolean(l > r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} > ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_lower_than(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Boolean(l < r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Boolean((l as f64) < r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Boolean(l < (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Boolean(l < r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} < ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_plus(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Integer(l + r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Double((l as f64) + r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Double(l + (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Double(l + r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} + ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_minus(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Integer(l - r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Double((l as f64) - r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Double(l - (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Double(l - r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} - ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_multiplication(&self, left: Object, right: Object) -> Result<Object, String> {
        match (left, right) {
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Integer(l * r)),
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Double((l as f64) * r)),
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Double(l * (r as f64))),
            (Object::Double(l), Object::Double(r)) => Ok(Object::Double(l * r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} * ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }

    fn eval_division(&self, left: Object, right: Object) -> Result<Object, String> {
        match (&left, &right) {
            (Object::Integer(_), Object::Integer(0)) => {
                Err(format!("Division by zero: ({left}) / ({right})"))
            }
            (Object::Integer(l), Object::Integer(r)) => Ok(Object::Integer(l / r)),
            (Object::Integer(_), Object::Double(0.0)) => {
                Err(format!("Division by zero: ({left}) / ({right})"))
            }
            (Object::Integer(l), Object::Double(r)) => Ok(Object::Double((*l as f64) / r)),
            (Object::Double(_), Object::Integer(0)) => {
                Err(format!("Division by zero: ({left}) / ({right})"))
            }
            (Object::Double(l), Object::Integer(r)) => Ok(Object::Double(l / (*r as f64))),
            (Object::Double(_), Object::Double(0.0)) => {
                Err(format!("Division by zero: ({left}) / ({right})"))
            }
            (Object::Double(l), Object::Double(r)) => Ok(Object::Double(l / r)),
            (l, r) => Err(format!(
                "Unsupported arguments of expression: ({l}):{} / ({r}):{}",
                l.object_type(),
                r.object_type()
            )),
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;

    #[test]
    fn test_function_expressions() {
        let cases = vec![
            (
                "fn(x) { x + 2 }", 
                Object::Function(
                    ExpressionNode::Function(
                        vec![Token::Ident("x".to_string())],
                        vec![StatementNode::Expression(Some(ExpressionNode::Expression(
                            Box::new(ExpressionNode::Identifier(Token::Ident("x".to_string()))),
                            Token::Plus,
                            Box::new(ExpressionNode::Integer(Token::Int(2)))
                        )))]
                    ),
                    Rc::new(RefCell::new(Environment::new())),
                )
            )
        ];
        
        for (input, expected) in cases {
            let actual = test_eval(input).unwrap();
            assert_eq!(actual, expected);
        }
    }
    
    #[test]
    fn test_let_statements() {
        let cases = vec![
            ("let five = 5;", Object::Integer(5)),
            ("let five = 5; five;", Object::Integer(5)),
            ("let ten = 10; let x = ten; x;", Object::Integer(10)),
            ("let x = 1; let y = x + 1; y;", Object::Integer(2)),
            ("let x = 1; let y = x + 1; x;", Object::Integer(1)),
            ("let a = 2; let b = a + a * a; let c = b; c;", Object::Integer(6)),
            ("let a = 2; let b = a + a * a; let c = b; c; a;", Object::Integer(2)),
            ("let a = 2; let b = a + a * a; let c = b; c; a; b;", Object::Integer(6)),
        ];

        for (input, expected) in cases {
            let actual = test_eval(input).unwrap();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_return_statements() {
        let cases = vec![
            ("return 5", Object::Integer(5)),
            ("return 5;", Object::Integer(5)),
            ("return true;", Object::Boolean(true)),
            ("return 2 + 2 * 2;", Object::Integer(6)),
            (
                r#"
                if 10 > 1 {
                    if 10 > 1 {
                        return 10;
                    }
                    return 1;
                }
                "#,
                Object::Integer(10),
            ),
        ];

        for (input, expected) in cases {
            let actual = test_eval(input).unwrap();
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn test_eval_if_expressions() {
        // then branch executed
        let evaluated = test_eval("if true { 10 }").unwrap();
        test_integer_object(evaluated, 10);

        // no else branch and condition is false -> null
        let evaluated = test_eval("if (false) { 10 }").unwrap();
        let &Object::Null = &evaluated else {
            panic!("expected Null, got {evaluated}")
        };

        // comparisons in conditions
        let evaluated = test_eval("if (1 < 2) { 10 }").unwrap();
        test_integer_object(evaluated, 10);

        let evaluated = test_eval("if 1 > 2 { 10 } else { 20 }").unwrap();
        test_integer_object(evaluated, 20);

        let evaluated = test_eval("if (1 < 2) { 10 } else { 20 }").unwrap();
        test_integer_object(evaluated, 10);

        // boolean results inside branches
        let evaluated = test_eval("if 1 < 2 { true } else { false }").unwrap();
        test_boolean_object(evaluated, true);
    }

    #[test]
    fn test_eval_integer_infix_expressions() {
        let cases = vec![
            ("1+4", 5),
            ("20-10", 10),
            ("2*2", 4),
            ("10/2", 5),
            ("-10/-5", 2),
            ("-10/5", -2),
        ];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_integer_object(evaluated, expected);
        }
    }

    #[test]
    fn test_eval_double_infix_expressions() {
        let cases = vec![
            ("1.11+4.1", 5.21),
            ("20.3-10", 10.3),
            ("2.5*2", 5.0),
            ("10/2.5", 4.0),
            ("10/-(2.5*2)", -2.0),
        ];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_double_object(evaluated, expected);
        }
    }

    #[test]
    fn test_eval_boolean_infix_expressions() {
        let cases = vec![
            ("true == false", false),
            ("!true == false", true),
            ("!true == !false", false),
            ("true == !false", true),
            ("!!true == !!false", false),
            ("!!true == !!true", true),
            ("1 != 2", true),
            ("1 != 1", false),
            ("1 == 1", true),
            ("1 < 2", true),
            ("2 < 1", false),
            ("2 < 2", false),
            ("1 > 2", false),
            ("1 + 1 == 2", true),
            ("1 + 1 != 3 - 1", false),
        ];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_boolean_object(evaluated, expected);
        }
    }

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
        let cases = vec![
            ("!true", false),
            ("!false", true),
            ("!!true", true),
            ("!!false", false),
        ];

        for (input, expected) in cases {
            let evaluated = test_eval(input).unwrap();
            test_boolean_object(evaluated, expected);
        }
    }

    fn test_integer_object(object: Object, expected: i64) {
        match object {
            Object::Integer(int) => assert_eq!(int, expected),
            other => panic!("unexpected type of object {other}"),
        }
    }

    fn test_double_object(object: Object, expected: f64) {
        match object {
            Object::Double(double) => assert_eq!(double, expected),
            other => panic!("unexpected type of object {other}"),
        }
    }

    fn test_boolean_object(object: Object, expected: bool) {
        match object {
            Object::Boolean(bool) => assert_eq!(bool, expected),
            other => panic!("unexpected type of object {other}"),
        }
    }

    fn test_eval(exp: &str) -> Result<Object, String> {
        let lexer = Lexer::new(exp);
        let mut parser = Parser::new(lexer)?;
        let program = parser.parse()?;

        Evaluator::new().eval(program)
    }
}
