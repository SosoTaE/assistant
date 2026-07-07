# 🎯 Advanced Question Generator - ACTIVATED

## What Was Activated

The **Proactive Question Generator** - an intelligent system that automatically identifies missing information and searches for answers before the AI even processes the request.

## How It Works

### Old Flow (AI Context Queries Only)
```
User: "Send message to John"
  ↓
AI thinks: "I need John's Telegram ID"
  ↓
AI: {"context_queries": ["What is John's Telegram ID?"], "status": "needs_context"}
  ↓
Engine searches memory
  ↓
AI tries again with results
```

### New Flow (Proactive Question Generation)
```
User: "Send message to John"
  ↓
🤔 Question Generator: "To send a Telegram message, I need Telegram ID"
  ↓
🔍 Auto-searches memory for "John Telegram ID chat_id contact"
  ↓
✅ Found in memory: "John's Telegram ID: 123456"
  ↓
📝 Injects answer into AI context BEFORE main processing
  ↓
AI: {"tool_call": {"command": "telegram_sender 123456 'hello'"}, "status": "complete"}
  ↓
✅ One-shot execution (no extra loops!)
```

## Key Features

### 1. **Intelligent Question Generation**
Uses a lightweight LLM call to analyze the request and predict what information is needed:
```rust
generate_questions(
    user_request,
    task_description,
    available_context,
    &active_provider,
    classification_model  // Uses cheaper model
).await
```

### 2. **Automatic Memory Search**
For each generated question, searches memory using multiple keywords:
```rust
Question {
    question_text: "What is John's Telegram ID?",
    search_keywords: ["John", "Telegram", "username", "chat_id", "contact"],
    required: true,
}
```

### 3. **Context Injection**
Found answers are injected into AI context:
```xml
<pre_searched_facts>
Q: What is John's Telegram ID?
A: user: John's Telegram ID is 123456
   bot: I've saved that information

Q: What is the team email?
A: team@company.com
</pre_searched_facts>
```

### 4. **Unanswered Question Guidance**
If questions can't be answered from memory, guides the AI:
```xml
<unanswered_questions>
- What is the meeting time? (Need for scheduling)
- What attachments to include? (Need for email composition)
Note: Use context_queries to ask user for this information
</unanswered_questions>
```

## Integration Points

### In engine.rs (lines 253-310)

**Before the main AI processing:**
1. ✅ Generate questions about what's needed
2. ✅ Search agent_memory for answers
3. ✅ Inject found answers into context
4. ✅ Mark unanswered questions for AI to handle

**During AI processing:**
- AI still has `context_queries` fallback if it needs more info
- Two-layer questioning system (proactive + reactive)

## Benefits

### Performance
- **Fewer AI loops**: Information gathered upfront
- **Cheaper**: Uses classification model for questions
- **Faster**: Parallel memory searches

### Intelligence
- **Proactive**: Anticipates needs before AI asks
- **Contextual**: Explains WHY information is needed
- **Prioritized**: Marks required vs optional questions

### User Experience
- **Fewer back-and-forth**: Gets info in advance
- **Clearer requests**: Explains what's missing and why
- **Smarter memory**: Stores Q&A pairs for future use

## Example Scenarios

### Scenario 1: Email Sending
```
User: "Email the report to the team"

Question Generator:
  ❓ What report file? (search: report, document, file, latest)
  ❓ Team email addresses? (search: team, email, colleagues)

Memory Search:
  ✅ Found: "Latest report: Q4_Report.pdf"
  ✅ Found: "Team emails: alice@co.com, bob@co.com"

Result:
  → One-shot execution, no user prompts needed!
```

### Scenario 2: Telegram Message
```
User: "Send John a message on Telegram"

Question Generator:
  ❓ John's Telegram ID? (search: John, Telegram, chat_id, contact)
  ❓ What message? (REQUIRED from user)

Memory Search:
  ✅ Found: "John's Telegram: @john_doe, ID: 987654"
  ❌ Not found: Message content

AI receives:
  ✅ John's ID pre-filled
  ⚠️ Needs to ask user for message content
```

### Scenario 3: No Missing Info
```
User: "What's the weather?"

Question Generator:
  {
    "questions": [],
    "reasoning": "No additional information needed - can check weather"
  }

Result:
  → Skip straight to main AI processing
```

## Configuration

Uses existing config settings:

```json
{
  "ai": {
    "classification_model": "claude-haiku-4-5"  // Used for question generation
  },
  "agent_memory": {
    "association_depth": 100  // Used for searching answers
  }
}
```

## Cost Impact

**Minimal:**
- Question generation: ~100 tokens (uses cheap classification model)
- Saves tokens by reducing AI loops
- Overall: **Net savings** in multi-loop scenarios

## Files Modified

- [src/question_generator.rs](src/question_generator.rs) - Updated for agent_memory
- [src/engine.rs:253-310](src/engine.rs#L253-L310) - Integrated before main AI processing

## Testing

```bash
# Rebuild
cargo build

# Test with a request that needs info
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "send a message to John on telegram"
  }'

# Check logs for:
# 🤔 Analyzing information needs...
# 📝 Generated N questions
# ✅ Found N answers in memory
# 🔍 Searching associative memory...
```

## Status

✅ **ACTIVATED** - Question generator is now part of the main engine flow!

---

**Result:** NAOKO is now **proactive** instead of just reactive! 🎉
