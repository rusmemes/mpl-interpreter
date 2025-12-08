use std::fmt::Display;

#[derive(PartialEq, Debug)]
pub enum Object {
    Integer(i64),
    Double(f64),
    Boolean(bool),
    String(String),
    Return(Box<Object>),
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
            Object::Null => write!(f, "null"),
        }
    }
}
