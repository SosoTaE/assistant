# Agent Memory API Setup & Testing Guide

This guide shows how to use **agent_memory** as a standalone API service with NAOKO-CORE.

---

## 🚀 Quick Start

### Step 1: Clone & Build Agent Memory

```bash
# Clone the agent_memory repository
git clone https://github.com/anthropics/agent_memory.git
cd agent_memory

# Build with Qdrant backend + OpenAI embeddings
cargo build --release --features "qdrant,openai"

# Or for development
cargo build --features "qdrant,openai"
```

### Step 2: Configure Agent Memory

Create `config.json` in the agent_memory directory:

```json
{
  "data_dir": "datas",
  "embedding_dim": 384,
  "retrieval_size": 5,
  "dedup_threshold": 0.92,
  "connection_threshold": 3,
  "association_depth": 2,
  "reflect_threshold": 0.7,
  "backend": "qdrant",
  "qdrant_url": "http://localhost:6333",
  "embedding_model": "openai",
  "llm_model": "gpt-4o-mini",
  "openai_api_key": "your-openai-key-here"
}
```

### Step 3: Set Environment Variables

```bash
# In agent_memory directory
export OPENAI_API_KEY="sk-..."
export AGENT_MEMORY_BACKEND="qdrant"
export AGENT_MEMORY_QDRANT_URL="http://localhost:6333"
export AGENT_MEMORY_EMBEDDING_MODEL="openai"
export AGENT_MEMORY_ADDR="127.0.0.1:8081"  # Different from NAOKO port 8080
```

### Step 4: Start Qdrant (if not running)

```bash
docker run -d -p 6333:6333 -p 6334:6334 \
  -v $(pwd)/qdrant_storage:/qdrant/storage \
  qdrant/qdrant
```

### Step 5: Start Agent Memory Server

```bash
cd agent_memory
cargo run --release --features "qdrant,openai" -- serve "127.0.0.1:8081"
```

You should see:
```
🧠 Agent Memory API server running on 127.0.0.1:8081
📊 Backend: Qdrant (http://localhost:6333)
🔗 Embedding: OpenAI
```

---

## 🧪 API Testing

### Test 1: Store Memories

```bash
# Store a single memory
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: test_user" \
  -d '{
    "batch": [
      "user: my name is Soso",
      "bot: nice to meet you, Soso"
    ]
  }'
```

**Response:**
```json
{
  "stored": 2,
  "ids": ["abc123", "def456"]
}
```

### Test 2: Query (Associative Retrieval)

```bash
# Query with association depth 2
curl -X GET "http://localhost:8081/api/query?q=what+is+my+name&association_depth=2" \
  -H "X-User-Id: test_user"
```

**Response:**
```json
{
  "memories": [
    {
      "id": "abc123",
      "text": "user: my name is Soso",
      "source": "user",
      "similarity": 0.92,
      "frequency": 1,
      "connections": ["def456"],
      "created_at": "2026-06-30T..."
    },
    {
      "id": "def456",
      "text": "bot: nice to meet you, Soso",
      "source": "assistant",
      "similarity": 0.65,
      "frequency": 1,
      "connections": ["abc123"],
      "created_at": "2026-06-30T..."
    }
  ]
}
```

### Test 3: List All Memories

```bash
curl -X GET http://localhost:8081/api/list \
  -H "X-User-Id: test_user"
```

### Test 4: View Graph

```bash
# Get graph representation
curl -X GET http://localhost:8081/api/graph \
  -H "X-User-Id: test_user"
```

### Test 5: Reflection (Auto-Link Similar Memories)

```bash
# Autonomous reflection (no LLM)
curl -X POST http://localhost:8081/api/reflect \
  -H "Content-Type: application/json" \
  -H "X-User-Id: test_user" \
  -d '{
    "threshold": 0.7
  }'
```

**Response:**
```json
{
  "linked": 5,
  "message": "Created 5 new connections"
}
```

### Test 6: AI Reflection (LLM-Guided)

```bash
# AI-powered reflection
curl -X POST http://localhost:8081/api/reflect_ai \
  -H "Content-Type: application/json" \
  -H "X-User-Id: test_user" \
  -d '{
    "threshold": 0.6,
    "limit": 50
  }'
```

### Test 7: Deduplication

```bash
# Merge semantic duplicates
curl -X POST http://localhost:8081/api/dedup \
  -H "Content-Type: application/json" \
  -H "X-User-Id: test_user" \
  -d '{
    "threshold": 0.92,
    "use_ai": true
  }'
```

### Test 8: Export Memory

```bash
# Export all memories to JSON
curl -X GET http://localhost:8081/api/export \
  -H "X-User-Id: test_user" \
  > memory_backup.json
```

### Test 9: Import Memory

```bash
# Import from JSON
curl -X POST http://localhost:8081/api/import \
  -H "Content-Type: application/json" \
  -H "X-User-Id: test_user" \
  -d @memory_backup.json
```

---

## 🔗 Web Graph Viewer

Open in browser:
```
http://localhost:8081/
```

This shows an interactive graph visualization of all memory nodes and their connections.

---

## 🧪 Full Test Scenario

### Store Conversation History

```bash
# Conversation 1: Telegram ID
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: what is my telegram ID?",
      "bot: Your Telegram ID is 1698254221"
    ]
  }'

# Conversation 2: Telegram username
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: do you know my telegram username?",
      "bot: Your Telegram username is @SosoTae"
    ]
  }'

# Conversation 3: Cat name
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: my cat is called კოტე",
      "bot: I will remember that your cat is კოტე"
    ]
  }'

# Conversation 4: Repeat cat name (frequency++)
curl -X POST http://localhost:8081/api/store \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{
    "batch": [
      "user: my cat is called კოტე",
      "bot: Yes, I remember კოტე is your cat"
    ]
  }'
```

### Query with Associations

```bash
# Query about Telegram
curl -X GET "http://localhost:8081/api/query?q=telegram&association_depth=2" \
  -H "X-User-Id: sosotae"

# Should return:
# - Telegram ID (direct match)
# - Telegram username (associated via co-occurrence)
# - Related conversations (graph walk)
```

### Run Reflection

```bash
# Auto-link similar memories
curl -X POST http://localhost:8081/api/reflect \
  -H "Content-Type: application/json" \
  -H "X-User-Id: sosotae" \
  -d '{"threshold": 0.7}'

# Now "telegram ID" and "telegram username" are connected!
```

### Check Graph

```bash
# View the graph
curl -X GET http://localhost:8081/api/graph \
  -H "X-User-Id: sosotae" | jq
```

---

## 📊 Testing Frequency Tracking

```bash
# Store same info 5 times
for i in {1..5}; do
  curl -X POST http://localhost:8081/api/store \
    -H "Content-Type: application/json" \
    -H "X-User-Id: sosotae" \
    -d '{
      "batch": ["user: my cat is კოტე"]
    }'
  sleep 1
done

# Query
curl -X GET "http://localhost:8081/api/query?q=cat+name" \
  -H "X-User-Id: sosotae" | jq

# Check frequency field - should be 5 or merged with higher frequency
```

---

## 🧪 Testing Co-occurrence Linking

```bash
# Store related info multiple times
for i in {1..4}; do
  curl -X POST http://localhost:8081/api/store \
    -H "Content-Type: application/json" \
    -H "X-User-Id: sosotae" \
    -d '{
      "batch": [
        "user: my boss email is boss@company.com",
        "bot: I will remember your boss email"
      ]
    }'
  sleep 1
done

# After 3+ co-occurrences, they auto-link!
# Check connections:
curl -X GET http://localhost:8081/api/list \
  -H "X-User-Id: sosotae" | jq '.memories[] | select(.text | contains("boss"))'
```

---

## 🔍 Testing Multi-User Isolation

```bash
# User 1
curl -X POST http://localhost:8081/api/store \
  -H "X-User-Id: user1" \
  -d '{"batch": ["user: my secret is ABC"]}'

# User 2
curl -X POST http://localhost:8081/api/store \
  -H "X-User-Id: user2" \
  -d '{"batch": ["user: my secret is XYZ"]}'

# User 1 query - should NOT see user2's data
curl -X GET "http://localhost:8081/api/query?q=secret" \
  -H "X-User-Id: user1"
# Returns: "my secret is ABC" only

# User 2 query
curl -X GET "http://localhost:8081/api/query?q=secret" \
  -H "X-User-Id: user2"
# Returns: "my secret is XYZ" only
```

---

## 📝 API Endpoint Reference

| Method | Endpoint | Description | Headers |
|--------|----------|-------------|---------|
| `POST` | `/api/store` | Store co-occurring batch | `X-User-Id` |
| `GET` | `/api/query` | Associative retrieval | `X-User-Id` |
| `GET` | `/api/list` | List all memories | `X-User-Id` |
| `GET` | `/api/graph` | Graph representation | `X-User-Id` |
| `POST` | `/api/reflect` | Autonomous reflection | `X-User-Id` |
| `POST` | `/api/reflect_ai` | AI-guided reflection | `X-User-Id` |
| `POST` | `/api/dedup` | Semantic deduplication | `X-User-Id` |
| `GET` | `/api/export` | Export memories to JSON | `X-User-Id` |
| `POST` | `/api/import` | Import from JSON | `X-User-Id` |
| `POST` | `/api/connect` | Manual link creation | `X-User-Id` |
| `POST` | `/api/disconnect` | Remove link | `X-User-Id` |

### Query Parameters

**`/api/query`:**
- `q` (required) - Query text
- `source` (optional) - Filter by source: `user` or `assistant`
- `association_depth` (optional, default: from config) - Graph traversal depth

**`/api/reflect`:**
```json
{
  "threshold": 0.7  // Cosine similarity cutoff
}
```

**`/api/reflect_ai`:**
```json
{
  "threshold": 0.6,  // Similarity cutoff
  "limit": 50        // Max pairs to consider
}
```

**`/api/dedup`:**
```json
{
  "threshold": 0.92,  // Duplicate threshold
  "use_ai": true      // Use LLM confirmation
}
```

---

## 🛠️ Troubleshooting

### Port Already in Use
```bash
# Check what's using port 8081
lsof -i :8081

# Kill the process
kill -9 <PID>

# Or use a different port
AGENT_MEMORY_ADDR="127.0.0.1:8082" cargo run -- serve
```

### Qdrant Connection Failed
```bash
# Check if Qdrant is running
curl http://localhost:6333/collections

# Restart Qdrant
docker restart <qdrant-container-id>
```

### OpenAI API Errors
```bash
# Check API key
echo $OPENAI_API_KEY

# Test manually
curl https://api.openai.com/v1/models \
  -H "Authorization: Bearer $OPENAI_API_KEY"
```

### Memory Not Found
```bash
# Check user_id matches
curl -X GET http://localhost:8081/api/list \
  -H "X-User-Id: sosotae"

# List all users (if supported)
curl -X GET http://localhost:8081/api/users
```

---

## 📈 Performance Testing

### Benchmark Query Speed

```bash
# Install hyperfine
cargo install hyperfine

# Benchmark query
hyperfine \
  'curl -s "http://localhost:8081/api/query?q=test" -H "X-User-Id: sosotae"' \
  --warmup 3
```

### Stress Test

```bash
# Install ab (Apache Bench)
sudo apt install apache2-utils  # Linux
brew install ab                  # Mac

# 1000 requests, 10 concurrent
ab -n 1000 -c 10 \
  -H "X-User-Id: sosotae" \
  "http://localhost:8081/api/query?q=test"
```

---

## 🔄 Continuous Testing Script

Create `test_agent_memory.sh`:

```bash
#!/bin/bash

API_URL="http://localhost:8081"
USER_ID="test_$(date +%s)"

echo "🧪 Testing Agent Memory API"
echo "User ID: $USER_ID"
echo ""

# Test 1: Store
echo "📝 Test 1: Storing memories..."
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{"batch": ["user: test message", "bot: test response"]}' | jq
echo ""

# Test 2: Query
echo "🔍 Test 2: Querying..."
curl -s -X GET "$API_URL/api/query?q=test" \
  -H "X-User-Id: $USER_ID" | jq
echo ""

# Test 3: Reflect
echo "🧠 Test 3: Reflection..."
curl -s -X POST "$API_URL/api/reflect" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{"threshold": 0.7}' | jq
echo ""

# Test 4: Export
echo "💾 Test 4: Export..."
curl -s -X GET "$API_URL/api/export" \
  -H "X-User-Id: $USER_ID" > /tmp/export_${USER_ID}.json
echo "Exported to /tmp/export_${USER_ID}.json"
echo ""

echo "✅ All tests completed!"
```

Make it executable:
```bash
chmod +x test_agent_memory.sh
./test_agent_memory.sh
```

---

## 🎯 Next Steps

1. ✅ Agent memory is running on port 8081
2. ✅ Test basic store/query works
3. ✅ Test reflection and deduplication
4. → **Integrate with NAOKO-CORE** (see [NAOKO_AGENT_MEMORY_CLIENT.md](NAOKO_AGENT_MEMORY_CLIENT.md))

---

## 📚 Additional Resources

- Agent Memory Repo: https://github.com/anthropics/agent_memory
- Integration Guide: [INTEGRATION.md](https://github.com/anthropics/agent_memory/blob/main/INTEGRATION.md)
- Scaling Guide: [SCALING.md](https://github.com/anthropics/agent_memory/blob/main/SCALING.md)
