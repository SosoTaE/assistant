# 🤔 Question Generation System - Demo Guide

## Overview

The question generation system allows NAOKO to **intelligently ask for missing information** before executing tasks. It searches memory first and only asks the user if information isn't found.

## How It Works

```
User: "Send a message to John on Telegram"
  ↓
NAOKO analyzes request
  ↓
Detects missing: John's Telegram username
  ↓
Searches memory with keywords: ["John", "Telegram", "username"]
  ↓
Not found in memory
  ↓
Asks user: "What is John's Telegram username?"
  ↓
User: "@john_doe"
  ↓
Stores answer in memory
  ↓
Next time: Uses stored information automatically!
```

## Running the Demo

### Method 1: Simple Script

```bash
./test_questions.sh
```

### Method 2: Direct Cargo

```bash
# Make sure API keys are set
export CLAUDE_API_KEY='your-key-here'

# Run the demo
cargo run --example test_question_generation
```

## What You'll See

The demo runs 4 scenarios:

### Scenario 1: Send Telegram Message
```
User: "Send a message to John on Telegram saying 'Meeting at 3pm'"
Available: Telegram installed, no contacts

NAOKO Generates:
❓ Question 1:
  📝 Text: What is John's Telegram username or chat ID?
  💡 Context: I need this to identify the correct recipient on Telegram
  🔍 Keywords: ["John", "Telegram", "username", "chat_id", "contact"]
  ⚠️  Required: true
```

### Scenario 2: Email with Attachment
```
User: "Email the report to the team"
Available: Email configured, no team contacts or reports

NAOKO Generates:
❓ Question 1:
  📝 Text: Which report should I send?
  💡 Context: I need the specific file or report name
  🔍 Keywords: ["report", "document", "file", "latest"]
  ⚠️  Required: true

❓ Question 2:
  📝 Text: What are the team members' email addresses?
  💡 Context: I need the recipient email addresses
  🔍 Keywords: ["team", "email", "address", "colleagues"]
  ⚠️  Required: true
```

### Scenario 3: Everything Available
```
User: "Check the weather"
Available: Location = San Francisco, Preferences = Celsius

NAOKO:
✅ No questions needed - all information available!
   Proceeding with task execution immediately.
```

### Scenario 4: Complex Multi-Step
```
User: "Download the latest 5 AI research papers, summarize them,
       and email the summary to my research team"

NAOKO Generates:
❓ Question 1:
  📝 Text: Which AI research topics or sources should I focus on?
  💡 Context: To find relevant recent papers
  🔍 Keywords: ["AI", "research", "papers", "arxiv", "topics"]
  ⚠️  Required: false
  🔧 Default: Latest papers from major conferences

❓ Question 2:
  📝 Text: What are your research team members' email addresses?
  💡 Context: To send the summary
  🔍 Keywords: ["team", "research", "email", "colleagues"]
  ⚠️  Required: true
```

## Example Output Format

When NAOKO asks questions, users see:

```
❓ I need some information to proceed:

1. What is John's Telegram username or chat ID?
   💡 Why: I need this to identify the correct recipient on Telegram
   (REQUIRED)

2. What message should I send?
   💡 Why: I need the message content
   (Default: "Hi")

Please provide the answers, or type 'skip' for optional questions.
```

## In Production

When integrated in the full system:

1. **Memory Search First**
   - Searches Qdrant vector DB using keywords
   - Checks recent conversations
   - Only asks if not found

2. **Smart Questioning**
   - Marks required vs optional
   - Provides context (why needed)
   - Suggests defaults when applicable

3. **Answer Storage**
   - Stores answers in vector DB
   - Links to context
   - Available for future requests

4. **Learning Over Time**
   ```
   First time:  Asks 3 questions
   Second time: Asks 1 question (2 found in memory)
   Third time:  Asks 0 questions (all in memory!)
   ```

## Customization

Edit `examples/test_question_generation.rs` to test your own scenarios:

```rust
let user_request = "Your custom request here";
let task_desc = "Task description";
let available_context = "What info is already available";

let questions = generate_questions(
    user_request,
    task_desc,
    available_context,
    &claude,
    "claude-sonnet-4",
).await?;
```

## Integration with Planning

Questions are generated **after planning** but **before execution**:

```
Phase 1: PLANNING
├─ Analyze task complexity
└─ Generate execution plan

Phase 2: QUESTION GENERATION ← Questions asked here!
├─ Detect missing information
├─ Search memory
└─ Ask user if needed

Phase 3: EXECUTION
├─ Execute with complete info
└─ Track progress
```

## Benefits

✅ **Reduces Failures** - Tasks don't fail due to missing info
✅ **Improves UX** - Clear, specific questions with context
✅ **Learns Over Time** - Never asks the same thing twice
✅ **Memory-First** - Minimizes user interruptions
✅ **Transparent** - Users understand why info is needed

## Next Steps

Try modifying the scenarios to test with your actual use cases!
