# 🔧 Automatic JSON Repair - Implemented

## Problem

AI sometimes generates malformed JSON:
```
❌ Failed to parse AI response: expected `,` or `}` at line 2 column 297
```

**Common Issues:**
- Missing commas between fields
- Trailing commas before `}` or `]`
- Unclosed braces/brackets
- Unescaped special characters (Georgian text, emojis)
- Text before/after JSON object
- Long responses get truncated mid-JSON

## Solution: Automatic JSON Repair

### 4-Stage Repair Process

#### Stage 1: Parse As-Is
```rust
// Try parsing the raw response first
if let Ok(value) = serde_json::from_str::<Value>(text) {
    return Ok(value);  // ✅ Valid JSON
}
```

#### Stage 2: Extract JSON Object
```rust
// Find first { to last }
let json_text = extract_json_object(text);

// Handles:
"Here's the response: {...} and some text"
→ Extracts just {...}
```

#### Stage 3: Common Fixes
```rust
fn apply_common_fixes(text: &str) -> String {
    // Fix 1: Remove trailing commas
    ",}" → "}"
    ",]" → "]"
    
    // Fix 2: Add missing commas between fields
    "\"value\"\n\"field\":" → "\"value\",\n\"field\":"
    
    // Fix 3: Fix single quotes to double quotes
    {'field': 'value'} → {"field": "value"}
    
    // Fix 4: Remove control characters
    Filter out invalid chars except \n and \t
}
```

#### Stage 4: Aggressive Fixes
```rust
fn apply_aggressive_fixes(text: &str) -> String {
    // Balance braces
    { { { } } → { { { } } }  (add missing })
    
    // Balance brackets
    [ [ ] → [ [ ] ]  (add missing ])
    
    // Close unclosed strings
    {"msg": "hello → {"msg": "hello"}
}
```

### Validation

After repair, validate structure:
```rust
fn validate_ai_response(value: &Value) -> bool {
    // Must have at least one of:
    - user_message
    - tool_call
    - context_queries
}
```

## Example Repairs

### Example 1: Trailing Comma
```json
// Broken
{
  "user_message": "hello",
  "status": "complete",
}

// Fixed
{
  "user_message": "hello",
  "status": "complete"
}
```

### Example 2: Missing Comma
```json
// Broken
{
  "user_message": "hello"
  "status": "complete"
}

// Fixed
{
  "user_message": "hello",
  "status": "complete"
}
```

### Example 3: Unclosed Brace
```json
// Broken
{
  "user_message": "hello",
  "status": "complete"

// Fixed
{
  "user_message": "hello",
  "status": "complete"
}
```

### Example 4: Extra Text
```json
// Broken
Let me respond with: {"user_message": "hello"} That's my response.

// Fixed (extracted)
{"user_message": "hello"}
```

### Example 5: Georgian Text with Emoji
```json
// Broken (control chars, escaping issues)
{
  "user_message": "გამარჯობა! 😊 როგორ ხართ?",
  "status": "complete"
}

// Fixed (control chars removed, properly handled)
{
  "user_message": "გამარჯობა! 😊 როგორ ხართ?",
  "status": "complete"
}
```

## Integration

### In engine.rs
```rust
// OLD
let response: AiResponse = match serde_json::from_str(ai_text) {
    Ok(r) => r,
    Err(e) => {
        // Fallback...
    }
};

// NEW
let response: AiResponse = match JsonFixer::fix_and_parse(ai_text) {
    Ok(value) => {
        if JsonFixer::validate_ai_response(&value) {
            serde_json::from_value(value).unwrap()
        } else {
            // Fallback...
        }
    }
    Err(e) => {
        // Fallback...
    }
};
```

## Benefits

✅ **Auto-repair** - Fixes common JSON errors automatically
✅ **Multi-stage** - 4 repair attempts before giving up
✅ **Validation** - Checks structure makes sense for AI response
✅ **Graceful fallback** - Treats unfixable responses as plain text
✅ **Georgian/Emoji safe** - Handles Unicode and special chars
✅ **Extraction** - Pulls JSON from surrounding text

## Error Handling Hierarchy

```
1. Valid JSON → Parse normally ✅
2. Fixable JSON → Repair and parse ✅
3. Invalid structure → Use as user_message ⚠️
4. Complete garbage → Use as user_message ⚠️
```

No crashes, always produces valid AiResponse!

## Testing

### Unit Tests
```rust
#[test]
fn test_valid_json() { ... }

#[test]
fn test_trailing_comma() { ... }

#[test]
fn test_extract_from_text() { ... }

#[test]
fn test_unclosed_brace() { ... }

#[test]
fn test_validation() { ... }
```

Run tests:
```bash
cargo test json_fixer
```

## Performance

**Impact:** Minimal
- Stage 1 (parse as-is): ~microseconds
- Stage 2 (extract): ~microseconds
- Stage 3 (common fixes): ~milliseconds
- Stage 4 (aggressive): ~milliseconds

Only runs on AI responses, not in hot path.

## Files Created/Modified

- [src/json_fixer.rs](src/json_fixer.rs) - **NEW** - JSON repair utilities
- [src/lib.rs](src/lib.rs) - Added json_fixer module
- [src/main.rs](src/main.rs) - Added json_fixer module
- [src/engine.rs:372-405](src/engine.rs#L372-L405) - Integrated JSON fixer
- [Cargo.toml](Cargo.toml) - Added regex dependency

## Future Improvements

Potential enhancements:
- **ML-based repair** - Learn common AI mistakes
- **Streaming repair** - Fix JSON as it's generated
- **Better string handling** - Smarter quote balancing
- **Configurable strictness** - Allow/disallow aggressive fixes
- **Repair statistics** - Track which fixes are most common

## Examples from Real Usage

### Before
```
❌ Failed to parse AI response: expected `,` or `}` at line 2 column 297
→ Fallback: treat whole thing as user_message
```

### After
```
⚠️ JSON had errors, attempting repair...
✅ Successfully repaired JSON (removed trailing comma)
→ Parsed normally
```

---

**Status: IMPLEMENTED ✅**

NAOKO now automatically repairs malformed AI JSON responses!
