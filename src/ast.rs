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
pub struct Identifier {
    pub token: Token,
}

#[derive(Debug)]
pub enum ExpressionNode {
    IdentifierNode(Identifier),
}

impl Node for StatementNode {
    fn token_literal(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.token_literal(),
            StatementNode::Return(stmt) => stmt.token_literal(),
        }
    }

    fn print_string(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.print_string(),
            StatementNode::Return(stmt) => stmt.print_string(),
        }
    }
}



impl Node for ExpressionNode {
    fn token_literal(&self) -> String {
        match self {
            ExpressionNode::IdentifierNode(ident) => ident.token_literal(),
        }
    }

    fn print_string(&self) -> String {
        match self {
            ExpressionNode::IdentifierNode(ident) => ident.print_string(),
        }
    }
}

impl Node for Program {
    fn token_literal(&self) -> String {
        if self.statements.is_empty() {
            String::from("")
        } else {
            match &self.statements[0] {
                StatementNode::Let(stmt) => stmt.token_literal(),
                StatementNode::Return(stmt) => stmt.token_literal(),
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
        match &self.token {
            Token::Ident(name) => name.clone(),
            _ => panic!(),
        }
    }

    fn print_string(&self) -> String {
        match &self.token {
            Token::Ident(name) => name.clone(),
            _ => panic!(),
        }
    }
}

impl Node for LetStatement {
    fn token_literal(&self) -> String {
        match &self.token {
            Token::Let => "let".to_string(),
            _ => panic!(),
        }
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
        match &self.token {
            Token::Return => "return".to_string(),
            _ => panic!(),
        }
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
