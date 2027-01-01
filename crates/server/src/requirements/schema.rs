//! Small validator for the checked-in closed JSON schema (no refs or vendor schema types).
use serde_json::Value;
/// A safe path uses only trusted schema property names and array indices.
/// Never echo a provider-controlled key, value, or JSON parser message.
pub(crate) fn failure(value: &Value, schema: &Value) -> Option<String> {
    fn locate(value: &Value, schema: &Value, path: &str) -> Option<String> {
        if valid(value, schema) {
            return None;
        }
        if let Some(branches) = schema.get("anyOf").and_then(Value::as_array) {
            // Choose only from checked-in discriminator names and enum values.
            for tag in ["requirement_type", "kind"] {
                if let Some(branch) = branches.iter().find(|branch| {
                    branch
                        .pointer(&format!("/properties/{tag}/enum"))
                        .and_then(Value::as_array)
                        .is_some_and(|options| value.get(tag).is_some_and(|v| options.contains(v)))
                }) {
                    return locate(value, branch, path);
                }
            }
            return Some(format!("{path}: value does not match an allowed format"));
        }
        if let (Some(object), Some(properties)) = (
            value.as_object(),
            schema.get("properties").and_then(Value::as_object),
        ) {
            if let Some(required) = schema.get("required").and_then(Value::as_array) {
                for key in required.iter().filter_map(Value::as_str) {
                    if !object.contains_key(key) {
                        return Some(format!("{path}.{key}: required field is missing"));
                    }
                }
            }
            if object.keys().any(|key| !properties.contains_key(key)) {
                return Some(format!("{path}: unexpected fields are not permitted"));
            }
            for (key, descriptor) in properties {
                if let Some(child) = object.get(key)
                    && let Some(error) = locate(child, descriptor, &format!("{path}.{key}"))
                {
                    return Some(error);
                }
            }
        } else if let Some(array) = value.as_array() {
            for (index, child) in array.iter().enumerate() {
                if let Some(error) = locate(child, &schema["items"], &format!("{path}[{index}]")) {
                    return Some(error);
                }
            }
        }
        Some(format!("{path}: invalid type, supported value, or length"))
    }
    locate(value, schema, "extraction")
}
pub(crate) fn valid(value: &Value, schema: &Value) -> bool {
    let Some(descriptor) = schema.as_object() else {
        return false;
    };
    if descriptor.keys().any(|key| {
        !matches!(
            key.as_str(),
            "type"
                | "properties"
                | "required"
                | "additionalProperties"
                | "items"
                | "anyOf"
                | "enum"
                | "minimum"
                | "minLength"
                | "maxLength"
                | "minItems"
                | "maxItems"
        )
    }) {
        return false;
    }

    if let Some(branches) = schema.get("anyOf").and_then(Value::as_array) {
        return branches.iter().any(|s| valid(value, s));
    }
    if let Some(options) = schema.get("enum").and_then(Value::as_array)
        && !options.contains(value)
    {
        return false;
    }
    match schema.get("type").and_then(Value::as_str) {
        Some("object") => {
            let Some(object) = value.as_object() else {
                return false;
            };
            let Some(properties) = schema.get("properties").and_then(Value::as_object) else {
                return false;
            };
            if schema
                .get("required")
                .and_then(Value::as_array)
                .is_some_and(|required| {
                    required
                        .iter()
                        .any(|key| !object.contains_key(key.as_str().unwrap_or("")))
                })
            {
                return false;
            }
            object
                .iter()
                .all(|(key, v)| properties.get(key).is_some_and(|s| valid(v, s)))
        }
        Some("array") => value.as_array().is_some_and(|values| {
            bounded(values.len(), schema, "minItems", "maxItems")
                && values.iter().all(|v| valid(v, &schema["items"]))
        }),
        Some("string") => value
            .as_str()
            .is_some_and(|s| bounded(s.chars().count(), schema, "minLength", "maxLength")),
        Some("number") => value.as_f64().is_some_and(f64::is_finite),
        Some("boolean") => value.is_boolean(),
        Some("null") => value.is_null(),
        Some("integer") => value.as_u64().is_some_and(|v| {
            schema
                .get("minimum")
                .and_then(Value::as_u64)
                .is_none_or(|min| v >= min)
        }),
        _ => false,
    }
}

fn bounded(n: usize, schema: &Value, min: &str, max: &str) -> bool {
    let minimum = schema.get(min).map(Value::as_u64);
    let maximum = schema.get(max).map(Value::as_u64);
    minimum.is_none_or(|v| v.is_some_and(|v| n as u64 >= v))
        && maximum.is_none_or(|v| v.is_some_and(|v| n as u64 <= v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn advisory_lengths_and_array_limits_are_enforced() {
        let text = json!({"type":"string","minLength":1,"maxLength":2});
        assert!(valid(&json!("éé"), &text));
        assert!(!valid(&json!(""), &text));
        assert!(!valid(&json!("abc"), &text));
        let array = json!({"type":"array","maxItems":1,"items":{"type":"string"}});
        assert!(valid(&json!(["a"]), &array));
        assert!(!valid(&json!(["a", "b"]), &array));
        assert!(!valid(
            &json!("a"),
            &json!({"type":"string","maxLength":"bad"})
        ));
    }
    #[test]
    fn closed_schema_rejects_missing_extra_and_unsupported_constraints() {
        let schema = json!({"type":"object","properties":{"value":{"type":"string"}},"required":["value"],"additionalProperties":false});
        assert!(valid(&json!({"value":"ok"}), &schema));
        assert!(!valid(&json!({}), &schema));
        assert!(!valid(&json!({"value":"ok","verified":true}), &schema));
        assert!(!valid(&json!({"value":5}), &schema));
        assert!(!valid(
            &json!("value"),
            &json!({"type":"string","pattern":"unsafe to ignore"})
        ));
    }
}
