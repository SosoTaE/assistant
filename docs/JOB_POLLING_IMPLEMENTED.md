# ⏳ Automatic Job Polling - Implemented

## What Changed

NAOKO now **automatically waits** for immediate execution jobs to complete and feeds results back to the AI.

## Old Behavior

```
User: "run system_stats"
  ↓
AI: {"tool_call": {"command": "system_stats"}, "status": "complete"}
  ↓
Engine: Dispatches job → Gets job ID → STOPS
  ↓
❌ AI never sees the output
❌ User never gets the stats
```

## New Behavior

```
User: "run system_stats"
  ↓
AI: {"tool_call": {"command": "system_stats"}, "status": "complete"}
  ↓
Engine: Dispatches job → Gets job ID → WAITS for completion
  ↓
⏳ Polls job status every 2 seconds
  ↓
✅ Job completes → Gets output
  ↓
🔄 Feeds <tool_result>OUTPUT</tool_result> back to AI
  ↓
AI: Sees results, sends response to user
  ↓
✅ User gets the actual stats!
```

## How It Works

### Immediate Execution (schedule: null)
```rust
// engine.rs
if is_immediate {
    if let Ok(job_id) = job_result.parse::<u32>() {
        println!("⏳ Waiting for job {} to complete...", job_id);
        
        // Poll until complete
        loop {
            let stdout = get_job_history(job_id, ...).await?;
            
            if stdout.contains("STATUS: succeeded") || 
               stdout.contains("STATUS: failed") {
                // Feed result back to AI
                messages.push(Message {
                    content: format!("<tool_result>{}</tool_result>", stdout)
                });
                break;
            }
            
            sleep(poll_interval).await;
        }
        
        continue;  // AI gets results in next loop
    }
}
```

### Scheduled Execution (schedule: {...})
```rust
else {
    // Scheduled job - don't wait
    println!("📅 Scheduled job created");
    messages.push(Message {
        content: "<tool_result>Scheduled job created</tool_result>"
    });
    continue;
}
```

## Configuration

Uses existing engine config:
```json
{
  "engine": {
    "job_poll_retries": 5,          // Max polling attempts
    "job_poll_interval_secs": 2     // Seconds between polls
  }
}
```

**Max wait time:** `5 retries × 2 seconds = 10 seconds`

## Example Flow

### Command Execution
```
User: "check disk space"

🔄 ReAct Loop 1/5
🤔 Analyzing information needs...
🔍 Searching associative memory...
📩 AI Response
🛠️  Executing: df -h

📋 Schedule value from AI: Null
   → Interpreted as: None (immediate execution)
🚀 Sending POST to http://localhost:3000/api/execute...
✅ Job dispatched successfully

⏳ Waiting for job 702 to complete...
   Poll 1/5: Job still running...
   Poll 2/5: Job still running...
✅ Job completed

🔄 ReAct Loop 2/5
📩 AI Response (includes disk space in user_message)
📤 Dispatching response...
✅ Task complete!
```

## Status Handling

### Old Statuses
- ~~`needs_followup`~~ - Removed (always follows up now)
- `complete` - Task done
- `needs_context` - Need memory search
- `waiting_for_user` - Need user input

### Tool Result Format
```xml
<tool_result>
STATUS: succeeded
FINISHED AT: "2026-07-02T10:57:34Z"
OUTPUT:
Filesystem      Size  Used Avail Use% Mounted on
/dev/sda1       100G   45G   50G  48% /
</tool_result>
```

AI sees this and can report results to user.

## Edge Cases Handled

### 1. Job Takes Too Long
```
⏳ Waiting for job 703 to complete...
   Poll 1/5: Job still running...
   Poll 2/5: Job still running...
   ...
   Poll 5/5: Job still running...
⚠️ Job still pending after 5 polls

<tool_result>Job 703 is still running</tool_result>
```
AI can inform user the job is taking longer.

### 2. Direct Output (Not a Job ID)
```
# If scheduler returns output directly instead of job ID
📄 Direct execution result
<tool_result>Command output here</tool_result>
```

### 3. Scheduled Job
```
📅 Scheduled job created: {"job_id": 704}
<tool_result>Scheduled job created</tool_result>
```
No polling, just confirmation.

## Benefits

✅ **Complete Feedback Loop** - AI sees command results
✅ **Better Responses** - AI can report actual output to user
✅ **Automatic Polling** - No manual status checking needed
✅ **Timeout Protection** - Won't wait forever (max 10s default)
✅ **Scheduled Jobs Unaffected** - Only waits for immediate execution

## System Prompt Updates

**Removed:**
```
"status": "complete | needs_context | needs_followup | waiting_for_user"
```

**Updated:**
```
"status": "complete | needs_context | waiting_for_user"

Tool execution results are automatically fed back to you - 
you'll see <tool_result> in next iteration
```

## Files Modified

- [src/engine.rs:477-544](src/engine.rs#L477-L544) - Automatic job polling logic
- [src/engine.rs:89](src/engine.rs#L89) - Removed needs_followup status
- [src/engine.rs:98-101](src/engine.rs#L98-L101) - Added tool result note

## Testing

```bash
# Rebuild
cargo build
cargo run

# Test with command that produces output
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "check system stats"
  }'

# Watch logs for:
# ⏳ Waiting for job X to complete...
# ✅ Job completed
# (AI should report actual stats in response)
```

---

**Status: IMPLEMENTED ✅**

NAOKO now automatically waits for job completion and feeds results to AI!
