use crate::ast::{ExpressionNode, Node};
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Display;
use std::rc::Rc;

#[derive(PartialEq, Debug, Clone)]
pub enum Object {
    Integer(i64),
    Double(f64),
    Boolean(bool),
    String(String),
    Return(Box<Object>),
    Function(ExpressionNode, Rc<RefCell<Environment>>),
    Null,
}

impl Object {
    pub fn object_type(&self) -> String {
        match self {
            Object::Integer(_) => String::from("Integer"),
            Object::Boolean(_) => String::from("Boolean"),
            Object::Double(_) => String::from("Double"),
            Object::String(_) => String::from("String"),
            Object::Return(_) => String::from("Return"),
            Object::Function(_, _) => String::from("Function"),
            Object::Null => String::from("Null"),
        }
    }
}

impl Display for Object {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Object::Integer(int) => write!(f, "{}", int),
            Object::Double(double) => write!(f, "{}", double),
            Object::Boolean(boolean) => write!(f, "{}", boolean),
            Object::String(string) => write!(f, "{}", string),
            Object::Return(b) => write!(f, "{}", *b),
            Object::Function(function, _) => write!(f, "{}", function.to_string()),
            Object::Null => write!(f, "null"),
        }
    }
}

#[derive(PartialEq, Debug, Clone)]
pub struct Environment {
    store: HashMap<String, Object>,
}

impl Environment {
    pub fn new() -> Self {
        Self {
            store: HashMap::new(),
        }
    }

    pub fn get(&self, key: &str) -> Option<Object> {
        self.store.get(key).map(|o| o.clone())
    }

    pub fn set(&mut self, key: String, value: Object) -> Object {
        self.store.insert(key, value.clone());
        value
    }
}
