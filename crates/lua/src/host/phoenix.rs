use crate::handle::Lua;
use serde_json::{Map, Value, json};

use super::api::Outcome;
use crate::wire::{host_names, host_send};

pub fn call(lua: &mut Lua) -> Outcome {
    lua.require_internal("astral.phoenix.call")?;
    let module = lua.check_text(1)?;
    let method = lua.check_text(2)?;

    let arguments = if lua.is_none_or_nil(3) {
        Value::Null
    } else {
        lua.to_json(3, 0)
            .ok_or("astral.phoenix.call: arguments must be JSON-like")?
    };

    let body = lua.opt_text(4, "")?;

    match host_send::call_json(&format!("{module}.{method}"), &arguments, body.as_bytes()) {
        Ok(()) => {
            lua.push_bool(true);
            Ok(1)
        }
        Err(error) => {
            lua.push_bool(false);
            lua.push_str(&error);
            Ok(2)
        }
    }
}

pub fn methods(lua: &mut Lua) -> Outcome {
    lua.require_internal("astral.phoenix.methods")?;
    let filter = lua.opt_text(1, "")?;
    let names: Map<String, Value> = host_names::matching(&filter)
        .into_iter()
        .map(|(name, number)| (name, json!(number)))
        .collect();
    lua.push_json(&Value::Object(names), 0);

    Ok(1)
}
