//! Small validator for the checked-in closed JSON schema (no refs or vendor schema types).
use serde_json::Value;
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
        Some("array") => value
            .as_array()
            .is_some_and(|values| values.iter().all(|v| valid(v, &schema["items"]))),
        Some("string") => value.is_string(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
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
