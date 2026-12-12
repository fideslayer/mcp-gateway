use serde_json::{Value, json};

// Audit only, never conversion: canonical schemas remain unchanged. Report reachable unconstrained
// payloads so downstream consumers cannot mistake Record<string, unknown> for a domain contract.
pub(super) fn audit_schema(
    schema: &Value,
    root: &Value,
    path: &str,
    seen: &mut Vec<String>,
    gaps: &mut Vec<Value>,
    tool: &str,
) {
    if let Some(reference) = schema["$ref"].as_str() {
        if seen.iter().any(|s| s == reference) {
            return;
        }
        seen.push(reference.to_owned());
        if let Some(target) = reference.strip_prefix('#').and_then(|p| root.pointer(p)) {
            audit_schema(target, root, reference, seen, gaps, tool);
        } else {
            gaps.push(json!({"tool": tool, "path": path, "reason": "unresolved_ref", "reference": reference}));
        }
        return;
    }
    if schema == true
        || (schema.is_object()
            && !["type", "enum", "const", "oneOf", "anyOf", "allOf", "$ref"]
                .iter()
                .any(|k| schema.get(k).is_some()))
    {
        gaps.push(json!({"tool": tool, "path": path, "reason": "unconstrained_value"}));
    } else if schema["type"] == "object"
        && schema.get("properties").is_none()
        && schema
            .get("additionalProperties")
            .is_none_or(|v| v == &Value::Bool(true))
    {
        gaps.push(json!({"tool": tool, "path": path, "reason": "unconstrained_object"}));
    }
    if let Some(properties) = schema["properties"].as_object() {
        for (key, value) in properties {
            audit_schema(
                value,
                root,
                &format!("{path}/properties/{key}"),
                seen,
                gaps,
                tool,
            );
        }
    }
    for key in ["items", "additionalProperties"] {
        if let Some(value) = schema.get(key).filter(|v| v.is_object()) {
            audit_schema(value, root, &format!("{path}/{key}"), seen, gaps, tool);
        }
    }
    for key in ["anyOf", "oneOf", "allOf"] {
        if let Some(values) = schema[key].as_array() {
            for (index, value) in values.iter().enumerate() {
                audit_schema(
                    value,
                    root,
                    &format!("{path}/{key}/{index}"),
                    seen,
                    gaps,
                    tool,
                );
            }
        }
    }
}
