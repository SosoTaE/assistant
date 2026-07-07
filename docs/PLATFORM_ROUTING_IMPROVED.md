# 🎯 Platform Routing Instructions - Improved

## Problem

The old system prompt was vague about how to respond:

```
## ⚠️ CRITICAL: PLATFORM RESPONSE ⚠️
Current request came from: **telegram**

Your response MUST be delivered back to the same platform.
```

**Issues:**
- ❌ Doesn't tell AI HOW to send response
- ❌ AI might think user_message alone is enough
- ❌ No mapping between platform → tool
- ❌ Inconsistent behavior across platforms

## Fix Applied

### New Explicit Instructions

```
## ⚠️ CRITICAL: PLATFORM ROUTING ⚠️
Current request came from: **{origin_channel}**

**HOW TO RESPOND:**
- telegram → Use telegram_sender tool in your tool_call
- discord → Use discord tool in your tool_call
- cli → Your user_message will be printed automatically
- email → Use email_sender tool in your tool_call

**RULE:** If the platform is telegram/discord/email, you MUST use the 
appropriate sender tool to deliver your response. The user_message field 
should contain what to send, and tool_call should execute the sender.
```

### What Changed

**Before:**
```json
// AI might do this:
{
  "user_message": "Hello from NAOKO!",
  "tool_call": null,
  "status": "complete"
}
// ❌ Message not sent to Telegram!
```

**After:**
```json
// AI will do this:
{
  "user_message": "Hello from NAOKO!",
  "tool_call": {
    "name": "dispatch_task",
    "args": {
      "command": "telegram_sender 1698254221 'Hello from NAOKO!'"
    }
  },
  "status": "complete"
}
// ✅ Message properly sent to Telegram!
```

## Platform Mapping

| Platform | Tool to Use | Auto-Handled? |
|----------|-------------|---------------|
| `telegram` | `telegram_sender <user_id> <message>` | No - needs tool_call |
| `discord` | `discord <channel> <message>` | No - needs tool_call |
| `email` | `email_sender <to> <subject> <body>` | No - needs tool_call |
| `cli` | None - user_message is printed | Yes - automatic |
| `internal_curl` | None - user_message returned | Yes - automatic |

## Benefits

### 1. **Consistency**
- AI always knows which tool to use
- No guessing based on platform
- Predictable behavior

### 2. **Reliability**
- Telegram responses actually sent to Telegram
- Discord responses sent to Discord
- No missing responses

### 3. **Clarity**
- Explicit mapping in prompt
- Clear rules about when to use tools
- Easy to extend for new platforms

### 4. **Better User Experience**
- Users get responses on the platform they used
- No need to check multiple platforms
- Faster response delivery

## Example Scenarios

### Scenario 1: Telegram Request
```
User (Telegram): "What's the weather?"
Origin: telegram

AI Response:
{
  "user_message": "The weather in Batumi is sunny, 22°C ☀️",
  "tool_call": {
    "name": "dispatch_task",
    "args": {
      "command": "telegram_sender 1698254221 'The weather in Batumi is sunny, 22°C ☀️'"
    }
  },
  "status": "complete"
}

Result: ✅ User receives message on Telegram
```

### Scenario 2: CLI Request
```
User (CLI): "cargo run"
Origin: cli

AI Response:
{
  "user_message": "System statistics: CPU 45%, RAM 2.1GB",
  "tool_call": null,
  "status": "complete"
}

Result: ✅ Message printed to console automatically
```

### Scenario 3: Discord Request
```
User (Discord): "Check server status"
Origin: discord

AI Response:
{
  "user_message": "Server is online. Uptime: 24 days",
  "tool_call": {
    "name": "dispatch_task",
    "args": {
      "command": "discord #general 'Server is online. Uptime: 24 days'"
    }
  },
  "status": "complete"
}

Result: ✅ User receives message on Discord
```

## Files Modified

- [src/engine.rs:69-99](src/engine.rs#L69-L99) - Enhanced system prompt with explicit platform routing

## Testing

```bash
# Rebuild
cargo build
cargo run

# Test Telegram routing
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "hello"
  }'

# Check logs for:
# 🛠️ Executing: telegram_sender ... (should appear)
```

## Additional Rules Added

Also added to CRITICAL RULES section:
```
- Match response method to origin platform (see PLATFORM ROUTING above)
```

This ensures AI checks the routing rules before responding.

---

**Status: IMPROVED ✅**

AI now has clear, explicit instructions for platform-specific response delivery!
