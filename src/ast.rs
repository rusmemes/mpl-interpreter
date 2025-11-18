use crate::token::Token;

trait Node {
    fn token_literal(&self) -> String;
    fn print_string(&self) -> String;
}

enum StatementNode {
    Let(LetStatement),
}

impl Node for StatementNode {
    fn token_literal(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.token_literal(),
        }
    }

    fn print_string(&self) -> String {
        match self {
            StatementNode::Let(stmt) => stmt.print_string(),
        }
    }
}

enum ExpressionNode {
    IdentifierNode(Identifier),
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

struct Program {
    statements: Vec<StatementNode>,
}

impl Node for Program {
    fn token_literal(&self) -> String {
        if self.statements.is_empty() {
            String::from("")
        } else {
            match &self.statements[0] {
                StatementNode::Let(stmt) => stmt.token_literal(),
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

struct Identifier {
    token: Token,
}

impl Node for Identifier {
    fn token_literal(&self) -> String {
        match &self.token {
            Token::Ident(_) => "Ident".to_string(),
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

struct LetStatement {
    token: Token,
    identifier: Identifier,
    value: Option<ExpressionNode>,
}

impl Node for LetStatement {
    fn token_literal(&self) -> String {
        match &self.token {
            Token::Let => "Let".to_string(),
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
