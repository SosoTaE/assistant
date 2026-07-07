# Agent Memory Quick Start Guide

Complete guide to set up and test agent_memory with NAOKO-CORE in 15 minutes.

---

## 🚀 Quick Setup (5 minutes)

### Step 1: Start Qdrant

```bash
# Terminal 1: Start Qdrant
docker run -d -p 6333:6333 -p 6334:6334 \
  -v $(pwd)/qdrant_storage:/qdrant/storage \
  --name qdrant \
  qdrant/qdrant

# Verify it's running
curl http://localhost:6333/collections
```

### Step 2: Clone & Build Agent Memory

```bash
# Terminal 2: Get agent_memory
git clone https://github.com/anthropics/agent_memory.git
cd agent_memory

# Build with Qdrant + OpenAI
cargo build --release --features "qdrant,openai"
```

### Step 3: Configure Agent Memory

```bash
# In agent_memory directory
export OPENAI_API_KEY="sk-..."
export AGENT_MEMORY_BACKEND="qdrant"
export AGENT_MEMORY_QDRANT_URL="http://localhost:6333"
export AGENT_MEMORY_EMBEDDING_MODEL="openai"
export AGENT_MEMORY_ADDR="127.0.0.1:8081"

# Start server
cargo run --release --features "qdrant,openai" -- serve "127.0.0.1:8081"
```

You should see:
```
🧠 Agent Memory API server running on 127.0.0.1:8081
```

---

## 🧪 Test It (5 minutes)

### Quick Test

```bash
# In NAOKO-CORE directory
cd "/home/sosotae/Documents/Naoko-core (1)"

# Make test script executable
chmod +x test_agent_memory.sh

# Run tests
./test_agent_memory.sh
```

Expected output:
```
🧪 Testing Agent Memory API for NAOKO-CORE
==========================================
✅ Server is running

📝 Test 1: Storing Telegram conversation
{
  "stored": 2,
  "ids": ["abc123", "def456"]
}

🔍 Test 6: Query Telegram (should get ID + username via associations)
{
  "memories": [
    {
      "text": "user: what is my telegram ID?",
      "frequency": 1,
      "similarity": 0.92,
      "connections": ["def456"]
    },
    ...
  ]
}

✅ All tests completed!
```

### Manual Test

```bash
# Store a memory
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{"batch": ["user: test", "bot: response"]}'

# Query it
curl -X GET "http://localhost:8081/api/query?q=test" \
  -H "X-User-Id: sosotae"
```

---

## 🔗 Integrate with NAOKO-CORE (5 minutes)

### Step 1: Update NAOKO Dependencies

```bash
# In NAOKO-CORE directory
# Already done - urlencoding added to Cargo.toml
cargo build
```

### Step 2: Run Example Integration

```bash
# Build and run the example
cargo run --example engine_with_agent_memory
```

Expected output:
```
🚀 NAOKO-CORE with Agent Memory
================================

Example 1: Process User Request
--------------------------------
📋 Processing request for user: sosotae
📨 Message: what is my telegram ID?
🌐 Platform: telegram

🔍 STEP 1: Searching memories (with associations)...
   Found 2 memories:
   1. user: what is my telegram ID? (freq: 1, sim: 0.95, 1 connections)
   2. bot: Your Telegram ID is 1698254221 (freq: 1, sim: 0.65, 1 connections)

🤖 STEP 2: Sending to AI with context...
   AI response generated

💾 STEP 3: Storing conversation in memory...
   Stored 2 memories
```

### Step 3: Update Your Config

```bash
# Copy the new config
cp config_agent_memory.json config.json

# Edit to set your API keys
nano config.json
```

---

## 📊 Verify Everything Works

### Check Agent Memory Status

```bash
# Health check
curl http://localhost:8081/health

# List all memories for your user
curl http://localhost:8081/api/list \
  -H "X-User-Id: sosotae" | jq

# View graph
curl http://localhost:8081/api/graph \
  -H "X-User-Id: sosotae" | jq
```

### Check Web UI

Open in browser:
```
http://localhost:8081/
```

You should see an interactive graph of your memories!

---

## 🎯 Test Real Scenarios

### Scenario 1: Frequency Tracking

```bash
# Store same info 3 times
for i in {1..3}; do
  curl -X POST http://localhost:8081/api/store \
    -H "Content-Type: application/json" \
    -H "X-User-Id: sosotae" \
    -d '{"batch": ["user: my cat is კოტე"]}'
  sleep 1
done

# Query - should show frequency = 3
curl "http://localhost:8081/api/query?q=cat" \
  -H "X-User-Id: sosotae" | jq '.memories[0].frequency'
```

### Scenario 2: Associative Retrieval

```bash
# Store related info
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: my telegram ID is 1698254221",
      "bot: noted"
    ]
  }'

curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: my telegram username is @SosoTae",
      "bot: got it"
    ]
  }'

# Run reflection to link them
curl -X POST http://localhost:8081/api/reflect \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{"threshold": 0.7}'

# Query with associations (depth=2)
curl "http://localhost:8081/api/query?q=telegram&association_depth=2" \
  -H "X-User-Id: sosotae" | jq
# Should return BOTH ID and username via graph connections!
```

### Scenario 3: Co-occurrence Linking

```bash
# Store user+bot pairs multiple times
for i in {1..4}; do
  curl -X POST http://localhost:8081/api/store \
    -H "Content-Type: application/json" \
    -H "X-User-Id: sosotae" \
    -d '{
      "batch": [
        "user: boss email?",
        "bot: boss@company.com"
      ]
    }'
  sleep 1
done

# After 3+ co-occurrences, they auto-link!
curl http://localhost:8081/api/list \
  -H "X-User-Id: sosotae" | \
  jq '.memories[] | select(.text | contains("boss")) | {text, connections}'
```

---

## 🔧 Integration into NAOKO Engine

### Replace Qdrant Calls

In `src/engine.rs`, replace:

```rust
// OLD: Direct Qdrant
let context = client.search_by_message(&event.message).await?;
```

With:

```rust
// NEW: Agent Memory
use crate::providers::agent_memory_client::{AgentMemoryClient, format_memories_as_history};

let memory_client = AgentMemoryClient::new(
    config.agent_memory.api_url.clone(),
    event.user_id.clone(),
);

let memories = memory_client.query(
    &event.message,
    config.agent_memory.association_depth,
    None,
    None,
).await?;

let context = format_memories_as_history(&memories);
```

### Store Conversations

After AI response:

```rust
// Store user + bot as co-occurring batch
let batch = vec![
    format!("user: {}", event.message),
    format!("bot: {}", ai_response.user_message),
];

memory_client.store(batch, None).await?;
```

### Background Maintenance

```rust
use tokio::time::{interval, Duration};

tokio::spawn(async move {
    let mut timer = interval(Duration::from_secs(3600)); // 1 hour
    
    loop {
        timer.tick().await;
        
        println!("🧠 Running memory maintenance...");
        
        // Reflect
        memory_client.reflect(0.7, None).await.ok();
        
        // Deduplicate
        memory_client.deduplicate(0.92, false, None).await.ok();
    }
});
```

---

## 📈 Performance Testing

### Benchmark Query Speed

```bash
# Install hyperfine
cargo install hyperfine

# Benchmark
hyperfine \
  'curl -s "http://localhost:8081/api/query?q=test" -H "X-User-Id: sosotae"' \
  --warmup 3
```

Expected: ~50-200ms per query

### Load Test

```bash
# Install Apache Bench
sudo apt install apache2-utils  # Linux
brew install ab                  # Mac

# 1000 requests, 10 concurrent
ab -n 1000 -c 10 \
  -H "X-User-Id: sosotae" \
  "http://localhost:8081/api/query?q=test"
```

---

## 🐛 Troubleshooting

### Agent Memory Server Won't Start

```bash
# Check if port 8081 is in use
lsof -i :8081

# Kill process if needed
kill -9 <PID>

# Or use different port
AGENT_MEMORY_ADDR="127.0.0.1:8082" cargo run -- serve
```

### Qdrant Connection Failed

```bash
# Check Qdrant status
docker ps | grep qdrant

# Restart if needed
docker restart qdrant

# Check logs
docker logs qdrant
```

### OpenAI API Errors

```bash
# Verify API key
echo $OPENAI_API_KEY

# Test it
curl https://api.openai.com/v1/models \
  -H "Authorization: Bearer $OPENAI_API_KEY"
```

### No Memories Returned

```bash
# Check user_id matches
curl http://localhost:8081/api/list \
  -H "X-User-Id: sosotae" | jq '.memories | length'

# If 0, store something first
curl -X POST http://localhost:8081/api/store \
  -H "X-User-Id: sosotae" \
  -d '{"batch": ["test"]}'
```

---

## ✅ Verification Checklist

- [ ] Qdrant running on port 6333
- [ ] Agent Memory running on port 8081
- [ ] Can store memories via curl
- [ ] Can query memories via curl
- [ ] Reflection works
- [ ] Web UI accessible at http://localhost:8081/
- [ ] NAOKO example runs successfully
- [ ] Tests pass: `./test_agent_memory.sh`

---

## 🎯 Next Steps

### For Testing

1. **Run all tests**: `./test_agent_memory.sh`
2. **Check web UI**: http://localhost:8081/
3. **Run example**: `cargo run --example engine_with_agent_memory`
4. **Benchmark**: Use hyperfine

### For Integration

1. **Update engine.rs**: Replace Qdrant calls with agent_memory_client
2. **Add maintenance job**: Background reflection + dedup
3. **Update config**: Use `config_agent_memory.json`
4. **Test with NAOKO**: Run full system

### For Production

1. **Docker Compose**: Package both services
2. **Monitoring**: Add metrics endpoint
3. **Backup**: Regular memory exports
4. **Tune thresholds**: Based on usage patterns

---

## 📚 Documentation

- **Full Setup Guide**: [AGENT_MEMORY_SETUP.md](AGENT_MEMORY_SETUP.md)
- **Integration Plan**: [AGENT_MEMORY_INTEGRATION.md](AGENT_MEMORY_INTEGRATION.md)
- **API Reference**: Agent Memory GitHub
- **Example Code**: [examples/engine_with_agent_memory.rs](examples/engine_with_agent_memory.rs)

---

## 💡 Tips

1. **Start Simple**: Test with curl before integrating
2. **Use Web UI**: Visualize the graph to understand connections
3. **Monitor Frequency**: Higher frequency = more confident
4. **Run Reflection**: Periodically to build connections
5. **Export Backups**: Before deduplication

---

## 🎉 Success!

If you can:
- ✅ Store and query memories
- ✅ See frequency tracking work
- ✅ View associations in web UI
- ✅ Run the example successfully

**You're ready to integrate agent_memory into NAOKO-CORE!** 🚀
