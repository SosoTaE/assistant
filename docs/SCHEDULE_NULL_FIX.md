# 🔧 Schedule Null Handling Fix

## Problem
Jobs failed with error:
```
❌ Job dispatch failed with status 400 Bad Request
Details: {"error":"schedule must contain at least one execution time","success":false}
```

## Root Cause

### JSON null ≠ Rust None

When AI returns this:
```json
{
  "tool_call": {
    "args": {
      "command": "system_stats",
      "schedule": null  // ← JSON null
    }
  }
}
```

The parsing resulted in:
```rust
args.get("schedule")  // → Some(&Value::Null)  ❌ Not None!
```

### The Problem Chain

**Step 1: Schedule extraction**
```rust
// engine.rs (OLD)
let schedule = args.get("schedule");  // Some(&Value::Null)
```

**Step 2: Passed to dispatch_job**
```rust
dispatch_job(command, schedule.cloned(), ...)  // Some(Value::Null)
```

**Step 3: Wrong endpoint selected**
```rust
// jobs.rs
let is_scheduled = schedule.is_some();  // TRUE! (should be false)

let url = if is_scheduled {
    "/api/create/job"  // ❌ WRONG - needs valid schedule
} else {
    "/api/execute"     // ✅ CORRECT - immediate execution
}
```

**Step 4: Job scheduler rejection**
```json
{
  "name": "AI Task",
  "command": "system_stats",
  "schedule": null  // ← Scheduler expects valid schedule or no field
}
```

Result: `"schedule must contain at least one execution time"`

## Fix Applied

### Convert JSON null → Rust None

```rust
// engine.rs (NEW)
let schedule = args.get("schedule")
    .and_then(|v| if v.is_null() { None } else { Some(v.clone()) });
```

**How it works:**
- If `schedule` field exists and is **null** → Returns `None`
- If `schedule` field exists and is **not null** → Returns `Some(schedule)`
- If `schedule` field doesn't exist → Returns `None`

### Remove Double Clone

```rust
// engine.rs (OLD)
dispatch_job(command, schedule.cloned(), ...)

// engine.rs (NEW)  
dispatch_job(command, schedule, ...)  // Already cloned in extraction
```

## Verification

### Test 1: Immediate Execution (schedule: null)
```json
{
  "command": "echo test",
  "schedule": null
}
```
→ Uses `/api/execute` endpoint ✅

### Test 2: Scheduled Execution
```json
{
  "command": "backup.sh",
  "schedule": {
    "times": ["daily", "weekly"]
  }
}
```
→ Uses `/api/create/job` endpoint ✅

### Test 3: No Schedule Field
```json
{
  "command": "echo test"
}
```
→ Uses `/api/execute` endpoint ✅

## Impact

✅ **Immediate execution works** (null schedule)
✅ **Scheduled jobs work** (valid schedule object)
✅ **Proper endpoint selection** (execute vs create/job)
✅ **No more 400 errors** on tool execution

## Files Changed

- [src/engine.rs:436-438](src/engine.rs#L436-L438) - Null-aware schedule extraction
- [src/engine.rs:446-451](src/engine.rs#L446-L451) - Remove double clone

## Testing

```bash
# Rebuild
cargo build

# Test immediate execution
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "run system_stats"
  }'

# Should see:
# ✅ Job dispatched successfully
# (not "schedule must contain at least one execution time")
```

---

**Status: FIXED ✅**

Jobs now execute immediately when schedule is null!
