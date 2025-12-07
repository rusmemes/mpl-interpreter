use std::fmt::Display;

pub enum Object {
    Integer(i64),
    Double(f64),
    Boolean(bool),
    Null,
}

impl Object {
    pub fn object_type(&self) -> String {
        match self {
            Object::Integer(_) => String::from("Integer"),
            Object::Boolean(_) => String::from("Boolean"),
            Object::Double(_) => String::from("Double"),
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
            Object::Null => write!(f, "null"),
        }
    }
}
