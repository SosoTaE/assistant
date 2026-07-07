/// JSON repair utilities for fixing common AI-generated JSON errors
use serde_json::Value;

pub struct JsonFixer;

impl JsonFixer {
    /// Try to fix and parse malformed JSON
    pub fn fix_and_parse(text: &str) -> Result<Value, String> {
        let text = text.trim();

        // 1. Try parsing as-is
        if let Ok(value) = serde_json::from_str::<Value>(text) {
            return Ok(value);
        }

        // 2. Extract JSON object (find first { to last })
        let json_text = Self::extract_json_object(text);

        // Try again after extraction
        if let Ok(value) = serde_json::from_str::<Value>(&json_text) {
            return Ok(value);
        }

        // 3. Try common fixes
        let fixed = Self::apply_common_fixes(&json_text);

        if let Ok(value) = serde_json::from_str::<Value>(&fixed) {
            return Ok(value);
        }

        // 4. Try aggressive fixes
        let aggressive_fixed = Self::apply_aggressive_fixes(&json_text);

        if let Ok(value) = serde_json::from_str::<Value>(&aggressive_fixed) {
            return Ok(value);
        }

        Err(format!("Could not parse or fix JSON. Text: {}", &text[..text.len().min(200)]))
    }

    /// Extract JSON object from text (first { to last })
    fn extract_json_object(text: &str) -> String {
        let start = text.find('{');
        let end = text.rfind('}');

        match (start, end) {
            (Some(s), Some(e)) if s < e => text[s..=e].to_string(),
            _ => text.to_string(),
        }
    }

    /// Apply common JSON fixes
    fn apply_common_fixes(text: &str) -> String {
        let mut fixed = text.to_string();

        // Fix 1: Remove trailing commas before } or ]
        fixed = fixed.replace(",}", "}");
        fixed = fixed.replace(",]", "]");

        // Fix 2: Add missing commas between fields
        // This is tricky - look for patterns like: "value" \n "field":
        fixed = regex::Regex::new(r#"("\s*)\n(\s*"[^"]+":)"#)
            .unwrap()
            .replace_all(&fixed, "$1,\n$2")
            .to_string();

        // Fix 3: Replace single quotes with double quotes (if safe)
        // Only do this for keys, not values
        fixed = regex::Regex::new(r#"'([^']+)':"#)
            .unwrap()
            .replace_all(&fixed, r#""$1":"#)
            .to_string();

        // Fix 4: Escape unescaped quotes in string values
        // This is complex and risky, skip for now

        // Fix 5: Remove control characters that break JSON
        fixed = fixed
            .chars()
            .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
            .collect();

        fixed
    }

    /// Apply aggressive fixes (may change meaning slightly)
    fn apply_aggressive_fixes(text: &str) -> String {
        let mut fixed = Self::apply_common_fixes(text);

        // Truncate at first major error
        // If we see unclosed strings or objects, try to close them

        // Count braces and try to balance
        let open_braces = fixed.matches('{').count();
        let close_braces = fixed.matches('}').count();

        if open_braces > close_braces {
            // Add missing closing braces
            for _ in 0..(open_braces - close_braces) {
                fixed.push('}');
            }
        }

        // Count brackets
        let open_brackets = fixed.matches('[').count();
        let close_brackets = fixed.matches(']').count();

        if open_brackets > close_brackets {
            for _ in 0..(open_brackets - close_brackets) {
                fixed.push(']');
            }
        }

        // Try to close unclosed strings (very aggressive)
        // Count quotes (excluding escaped ones)
        let quote_count = fixed.matches('"')
            .filter(|_| true) // Would need to check for escaping
            .count();

        if quote_count % 2 != 0 {
            // Odd number of quotes - try to close the last string
            // Find last quote and add another before the next special char
            if let Some(last_quote_pos) = fixed.rfind('"') {
                // If there's text after, try to close before next control char
                let after = &fixed[last_quote_pos + 1..];
                if let Some(control_pos) = after.find(|c: char| c == ',' || c == '}' || c == ']') {
                    let insert_pos = last_quote_pos + 1 + control_pos;
                    fixed.insert(insert_pos, '"');
                } else {
                    // Just append at the end
                    fixed.push('"');
                }
            }
        }

        fixed
    }

    /// Validate that parsed JSON has required AI response fields
    pub fn validate_ai_response(value: &Value) -> bool {
        // Must be an object
        if !value.is_object() {
            return false;
        }

        let obj = value.as_object().unwrap();

        // Must have at least one of: user_message, tool_call, context_queries
        obj.contains_key("user_message") ||
        obj.contains_key("tool_call") ||
        obj.contains_key("context_queries")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_json() {
        let json = r#"{"user_message": "hello", "status": "complete"}"#;
        let result = JsonFixer::fix_and_parse(json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_trailing_comma() {
        let json = r#"{"user_message": "hello", "status": "complete",}"#;
        let result = JsonFixer::fix_and_parse(json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_extract_from_text() {
        let text = r#"Here is the response: {"user_message": "hello"} And some trailing text"#;
        let result = JsonFixer::fix_and_parse(text);
        assert!(result.is_ok());
    }

    #[test]
    fn test_unclosed_brace() {
        let json = r#"{"user_message": "hello", "status": "complete""#;
        let result = JsonFixer::fix_and_parse(json);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validation() {
        let json = r#"{"user_message": "hello"}"#;
        let value = serde_json::from_str::<Value>(json).unwrap();
        assert!(JsonFixer::validate_ai_response(&value));

        let bad_json = r#"{"random_field": "hello"}"#;
        let bad_value = serde_json::from_str::<Value>(bad_json).unwrap();
        assert!(!JsonFixer::validate_ai_response(&bad_value));
    }
}
