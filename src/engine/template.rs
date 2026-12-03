use serde_json::Value;

pub fn lookup<'a>(ctx: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = ctx;
    for part in path.split('.') {
        current = match current {
            Value::Object(map) => map.get(part)?,
            Value::Array(items) => items.get(part.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(current)
}

/// Replace every `{{ path }}` with the value found in `ctx`. Missing or null -> empty string.
pub fn render(template: &str, ctx: &Value) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find("}}") {
            Some(end) => {
                match lookup(ctx, after[..end].trim()) {
                    Some(Value::String(text)) => out.push_str(text),
                    Some(Value::Null) | None => {}
                    Some(other) => out.push_str(&other.to_string()),
                }
                rest = &after[end + 2..];
            }
            None => {
                out.push_str(&rest[start..]);
                return out;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn renders_paths_arrays_and_missing_values() {
        let ctx = json!({"trigger": {"name": "Ada", "amount": 42, "items": [{"id": "x1"}]}, "steps": {}});
        assert_eq!(render("Hi {{trigger.name}}", &ctx), "Hi Ada");
        assert_eq!(render("{{ trigger.amount }}", &ctx), "42");
        assert_eq!(render("{{trigger.items.0.id}}", &ctx), "x1");
        assert_eq!(render("[{{trigger.nope}}]", &ctx), "[]");
        assert_eq!(render("open {{ never closed", &ctx), "open {{ never closed");
        assert_eq!(render("no vars", &ctx), "no vars");
    }
}
