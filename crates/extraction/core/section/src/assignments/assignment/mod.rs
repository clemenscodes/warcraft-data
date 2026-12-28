pub mod key;
pub mod value;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

use key::Key;
use value::Value;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Assignment {
    key: Key,
    value: Value,
}

impl Layer for Assignment {
    type Layer = DomainLayer;
}

impl ValueObject for Assignment {}

impl Assignment {
    pub fn key(&self) -> &Key {
        &self.key
    }

    pub fn value(&self) -> &Value {
        &self.value
    }
}

impl From<(&str, &str)> for Assignment {
    fn from((key_text, value_text): (&str, &str)) -> Self {
        let key = Key::from(key_text);
        let value = Value::from(value_text);
        Self { key, value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_assignment_yields_its_key_and_its_value() {
        let key_text = "Hotkey";
        let value_text = "F";

        let assignment = Assignment::from((key_text, value_text));

        assert_eq!(assignment.key(), &Key::from("Hotkey"));
        assert_eq!(assignment.value(), &Value::from("F"));
    }
}
