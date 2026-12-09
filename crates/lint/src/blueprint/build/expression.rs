use serde_json::{Map, json};

use super::Builder;
use crate::syntax::print_expression;
use crate::syntax::tree::{Expression, FieldKind, Part};

impl Builder {
    pub(super) fn expression(&mut self, expression: &Expression, key: &str) -> u32 {
        let key = key.to_owned();

        match expression {
            Expression::Call {
                callee,
                arguments,
                style,
            } => self.call("call_value", key, callee, None, arguments, style.as_ref()),
            Expression::Method {
                object,
                name,
                arguments,
                style,
            } => self.call(
                "method_value",
                key,
                object,
                Some(name),
                arguments,
                style.as_ref(),
            ),
            Expression::Function { function } => {
                let id = self.add("closure", key.clone(), Map::new());
                self.function_values(id, function, &key);
                id
            }
            Expression::Lambda { parameters, body } => {
                let id = self.add("lambda", key.clone(), Map::new());
                self.set(id, "params", json!(parameters.join(", ")));
                self.input(body, id, "result", &key);
                id
            }
            Expression::Table { fields, multiline } => {
                let id = self.add("table", key.clone(), Map::new());
                let mut keys = Vec::new();
                let mut layout = Vec::new();

                for (index, field) in fields.iter().enumerate() {
                    let number = index + 1;

                    match &field.kind {
                        FieldKind::Positional { value } => {
                            keys.push("#".to_owned());
                            self.input(value, id, &format!("f{number}"), &key);
                        }
                        FieldKind::Named { name, value } => {
                            keys.push(name.clone());
                            self.input(value, id, &format!("f{number}"), &key);
                        }
                        FieldKind::Keyed {
                            key: field_key,
                            value,
                        } => {
                            keys.push("[]".to_owned());
                            self.input(field_key, id, &format!("k{number}"), &key);
                            self.input(value, id, &format!("f{number}"), &key);
                        }
                    }

                    layout.push(json!({
                        "comments": field.comments,
                        "trailing": field.trailing,
                        "blank_before": field.blank_before,
                        "blank_after_comments": field.blank_after_comments,
                    }));
                }

                self.set(id, "keys", json!(keys.join(", ")));
                self.meta(id, "fields", json!(layout));

                if *multiline {
                    self.meta(id, "multiline", json!(true));
                }

                id
            }
            Expression::Binary {
                operator,
                left,
                right,
            } => {
                let id = self.add("binary", key.clone(), Map::new());
                self.set(id, "operator", json!(operator));
                self.input(left, id, "left", &key);
                self.input(right, id, "right", &key);
                id
            }
            Expression::Unary { operator, operand } => {
                let id = self.add("unary", key.clone(), Map::new());
                self.set(id, "operator", json!(operator));
                self.input(operand, id, "operand", &key);
                id
            }
            Expression::Index { object, key: index } => {
                let id = self.add("index", key.clone(), Map::new());
                self.input(object, id, "object", &key);
                self.input(index, id, "key", &key);
                id
            }
            Expression::Member { object, name } => {
                let id = self.add("member", key.clone(), Map::new());
                self.set(id, "name", json!(name));
                self.input(object, id, "object", &key);
                id
            }
            Expression::Interpolated { quote, parts } => {
                let id = self.add("interpolated", key.clone(), Map::new());
                let mut template = String::new();
                let mut hole = 0;

                for part in parts {
                    match part {
                        Part::Text { text } => template.push_str(text),
                        Part::Value { value } => {
                            hole += 1;
                            template.push_str("{}");
                            self.input(value, id, &format!("p{hole}"), &key);
                        }
                    }
                }

                self.set(id, "template", json!(template));
                self.meta(id, "quote", json!(quote));
                id
            }
            Expression::Paren { inner } => {
                let id = self.add("paren", key.clone(), Map::new());
                self.input(inner, id, "inner", &key);
                id
            }
            Expression::New { class, arguments } => {
                let id = self.add("new", key.clone(), Map::new());
                self.set(id, "count", json!(arguments.len()));
                self.input(class, id, "class", &key);
                self.inputs(arguments, id, "a", &key);
                id
            }
            leaf => {
                let id = self.add("paren", key.clone(), Map::new());
                self.meta(id, "bare", json!(true));
                self.set(id, "inner", json!(print_expression(leaf)));
                id
            }
        }
    }
}
