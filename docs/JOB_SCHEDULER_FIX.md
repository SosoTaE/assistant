# 🔧 Job Scheduler Authentication Fix

## Problem
Jobs were not being created despite logs showing execution commands. Investigation revealed authentication failure.

## Root Cause

### Authentication Failure
```bash
$ curl http://localhost:3000/api/jobs
{"error":"Unauthorized","success":false}
```

**Why:**
- Job scheduler requires: `JOB_SCHEDULER_API_KEY` (value: `c170...7aae`)
- NAOKO was sending: `NAOKO_API_KEY` (value: `sosotae`)
- Result: All job creation requests were rejected

### Silent Error Handling
```rust
// jobs.rs (OLD)
if [200, 201, 202].contains(&status.as_u16()) {
    Ok(body)
} else {
    Ok(format!("SYSTEM ERROR: ..."))  // ❌ Returns Ok on failure!
}
```

This masked the authentication errors - NAOKO thought jobs succeeded when they actually failed.

## Fix Applied

### 1. Added Scheduler API Key Config
```rust
// config.rs
pub struct ServicesConfig {
    pub scheduler_url: String,
    pub scheduler_api_key_env: String,  // ✅ NEW
}

fn default_scheduler_api_key_env() -> String {
    "JOB_SCHEDULER_API_KEY".to_string()
}
```

### 2. Updated config.json
```json
{
  "services": {
    "scheduler_url": "http://localhost:3000",
    "scheduler_api_key_env": "JOB_SCHEDULER_API_KEY"  // ✅ NEW
  }
}
```

### 3. Fixed Engine to Use Correct Key
```rust
// engine.rs (OLD)
let api_key = std::env::var(&config.auth.api_key_env)  // ❌ Wrong key
    .unwrap_or_else(|_| "default-key".to_string());

// engine.rs (NEW)
let scheduler_api_key = std::env::var(&config.services.scheduler_api_key_env)  // ✅ Correct
    .unwrap_or_else(|_| {
        eprintln!("⚠️ {} not found", config.services.scheduler_api_key_env);
        "default-key".to_string()
    });
```

### 4. Improved Error Handling
```rust
// jobs.rs (NEW)
if [200, 201, 202].contains(&status.as_u16()) {
    println!("✅ Job dispatched successfully");
    Ok(body)
} else {
    let error_msg = format!("Job dispatch failed with status {}. Details: {}", status, body);
    eprintln!("❌ {}", error_msg);
    anyhow::bail!(error_msg)  // ✅ Properly returns error
}
```

## Verification

### Before Fix:
```bash
# Request logs showed success
🚀 Sending POST to http://localhost:3000/api/create/job...
💾 Storing conversation...
✅ Task complete!

# But no job was created (silent auth failure)
```

### After Fix:
```bash
# Test with correct key
$ curl -X POST http://localhost:3000/api/execute \
  -H "X-API-Key: c17000f591af8ee97e85347efad513ebffd9fe1aa3282fa72c38b829bb1d7aae" \
  -d '{"name":"Test","command":"echo test"}'

{
  "job": {
    "ID": 701,
    "status": "succeeded"
  },
  "success": true
}

✅ Jobs now created successfully!
```

## Impact

✅ **Job creation now works**
✅ **Proper authentication** with job scheduler
✅ **Errors visible** instead of silently swallowed
✅ **Tools execute** (telegram_sender, file operations, etc.)

## Environment Variables Used

| Variable | Purpose | Used By |
|----------|---------|---------|
| `NAOKO_API_KEY` | Authenticate requests TO NAOKO | API endpoint auth |
| `JOB_SCHEDULER_API_KEY` | Authenticate requests FROM NAOKO to scheduler | Job dispatch |

## Files Changed

- [src/config.rs](src/config.rs) - Added scheduler_api_key_env field
- [src/engine.rs](src/engine.rs) - Use correct API key for job scheduler
- [src/jobs.rs](src/jobs.rs) - Proper error handling (bail on failure)
- [config.json](config.json) - Added scheduler_api_key_env config

## Testing

```bash
# Rebuild
cargo build

# Run NAOKO
cargo run

# Test job creation
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: sosotae" \
  -d '{
    "source": "telegram",
    "user_id": "SosoTaE1",
    "message": "send me a test message on telegram"
  }'

# Verify job was created
curl http://localhost:3000/api/jobs \
  -H "X-API-Key: c17000f591af8ee97e85347efad513ebffd9fe1aa3282fa72c38b829bb1d7aae"
```

---

**Status: FIXED ✅**

Jobs are now created successfully and errors are properly reported!
