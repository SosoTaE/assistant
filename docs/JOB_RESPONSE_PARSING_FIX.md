# 🔧 Job Response Parsing - Fixed

## Problem

The system wasn't properly parsing job scheduler responses, leading to:
- "📄 Direct execution result" instead of polling
- Job output not being retrieved
- AI not seeing command results

## Root Cause

### What Scheduler Actually Returns

**Execute endpoint** (`/api/execute`):
```json
{
  "job": {
    "ID": 721,
    "status": "succeeded",
    "command": "echo hello",
    ...
  },
  "success": true
}
```

**History endpoint** (`/api/job/721/history`):
```json
{
  "data": [
    {
      "ID": 715,
      "status": "succeeded",
      "output": "hello\n",
      "finishedAt": "2026-07-02T11:45:45Z",
      "jobId": 721
    }
  ],
  "success": true
}
```

### What Code Expected

The code tried to parse the response as just a number:
```rust
// OLD
if let Ok(job_id) = job_result.parse::<u32>() {
    // This failed because job_result was JSON, not a number
}
```

Result: Fell through to "Direct execution result" branch

## Fix Applied

### 1. Added Response Models

```rust
// models.rs
#[derive(Deserialize, Debug)]
pub struct JobResponse {
    pub job: JobInfo,
    pub success: bool,
}

#[derive(Deserialize, Debug)]
pub struct JobInfo {
    #[serde(rename = "ID")]
    pub id: u32,
    pub status: String,
}
```

### 2. Parse JSON Response

```rust
// jobs.rs (NEW)
if [200, 201, 202].contains(&status.as_u16()) {
    let body = response.text().await.unwrap_or_default();
    
    // Parse JSON to extract job ID
    if let Ok(job_response) = serde_json::from_str::<JobResponse>(&body) {
        println!("   Job ID: {}, Status: {}", job_response.job.id, job_response.job.status);
        Ok(job_response.job.id.to_string())  // Return just the ID
    } else {
        Ok(body)  // Fallback
    }
}
```

### 3. Improved History Formatting

```rust
// jobs.rs (NEW)
let result_string = format!(
    "STATUS: {}\nFINISHED_AT: {}\nOUTPUT:\n{}",
    latest_run.status,
    latest_run.finished_at.as_deref().unwrap_or("unknown"),
    latest_run.output.trim()
);
```

### 4. Better Status Detection

```rust
// engine.rs (NEW)
if stdout.contains("STATUS: succeeded") || stdout.contains("STATUS: failed") {
    println!("✅ Job completed");
    // Feed result to AI
    break;
} else if stdout.contains("STATUS: pending") {
    // Still running, continue polling
} else {
    // Unknown status, treat as complete
    break;
}
```

## Flow Now

### Execute Request
```
POST /api/execute
{
  "name": "AI Task",
  "command": "echo hello"
}

Response:
{
  "job": {"ID": 721, "status": "succeeded"},
  "success": true
}

Parsed → Job ID: 721
```

### Poll for Results
```
GET /api/job/721/history

Response:
{
  "data": [
    {"status": "succeeded", "output": "hello\n", ...}
  ]
}

Formatted:
STATUS: succeeded
FINISHED_AT: 2026-07-02T11:45:45Z
OUTPUT:
hello
```

### Fed to AI
```xml
<tool_result>
STATUS: succeeded
FINISHED_AT: 2026-07-02T11:45:45Z
OUTPUT:
hello
</tool_result>
```

## Example Logs

### Before Fix
```
🛠️  Executing: echo hello
✅ Job dispatched successfully
📄 Direct execution result
❌ No polling, no output
```

### After Fix
```
🛠️  Executing: echo hello
✅ Job dispatched successfully
   Job ID: 721, Status: succeeded
⏳ Waiting for job 721 to complete...
   Poll 1/5: Job still running...
✅ Job completed: STATUS: succeeded

🔄 ReAct Loop 2/5
<AI sees the output and reports it to user>
```

## Status Messages

| Status | Meaning | Action |
|--------|---------|--------|
| `succeeded` | Job completed successfully | Return output |
| `failed` | Job failed with error | Return error output |
| `pending` | Still running | Continue polling |
| Other | Unknown state | Treat as complete, return what we have |

## Benefits

✅ **Proper JSON parsing** - Handles scheduler's actual response format
✅ **Job ID extraction** - Gets ID from response object
✅ **Successful polling** - Now waits and retrieves results
✅ **Clean output** - Formatted for AI consumption
✅ **Status awareness** - Knows when job is done vs still running

## Files Modified

- [src/models.rs:67-76](src/models.rs#L67-L76) - Added JobResponse and JobInfo
- [src/jobs.rs:3](src/jobs.rs#L3) - Import JobResponse
- [src/jobs.rs:40-53](src/jobs.rs#L40-L53) - Parse JSON response
- [src/jobs.rs:83-91](src/jobs.rs#L83-L91) - Improved history formatting
- [src/engine.rs:510-527](src/engine.rs#L510-L527) - Better status detection

## Testing

```bash
# Rebuild
cargo build
cargo run

# Test command execution
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "run system_stats"
  }'

# Should see:
# ✅ Job dispatched successfully
#    Job ID: 722, Status: succeeded
# ⏳ Waiting for job 722 to complete...
# ✅ Job completed: STATUS: succeeded
```

---

**Status: FIXED ✅**

Job responses are now properly parsed and results are retrieved!
