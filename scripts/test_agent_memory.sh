#!/bin/bash

# Test script for agent_memory integration with NAOKO-CORE
# This tests the agent_memory API before integrating into NAOKO

set -e  # Exit on error

API_URL="http://localhost:8081"
USER_ID="sosotae"

echo "🧪 Testing Agent Memory API for NAOKO-CORE"
echo "=========================================="
echo "API URL: $API_URL"
echo "User ID: $USER_ID"
echo ""

# Colors
GREEN='\033[0;32m'
BLUE='\033[0;34m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if server is running
echo -e "${BLUE}🔍 Checking if agent_memory server is running...${NC}"
if ! curl -s "$API_URL/health" > /dev/null 2>&1; then
    echo -e "${YELLOW}⚠️  Agent memory server is not running!${NC}"
    echo ""
    echo "Start it with:"
    echo "  cd agent_memory"
    echo "  cargo run --release --features 'qdrant,openai' -- serve '127.0.0.1:8081'"
    echo ""
    exit 1
fi
echo -e "${GREEN}✅ Server is running${NC}"
echo ""

# Test 1: Store Telegram conversation
echo -e "${BLUE}📝 Test 1: Storing Telegram conversation${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: what is my telegram ID?",
      "bot: Your Telegram ID is 1698254221"
    ]
  }' | jq
echo ""

# Test 2: Store username
echo -e "${BLUE}📝 Test 2: Storing Telegram username${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: my telegram username",
      "bot: Your Telegram username is @SosoTae"
    ]
  }' | jq
echo ""

# Test 3: Store cat name (first time)
echo -e "${BLUE}📝 Test 3: Storing cat name (frequency test - 1/3)${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: my cat is called კოტე",
      "bot: I will remember that your cat is კოტე"
    ]
  }' | jq
echo ""

# Test 4: Store cat name again (frequency++)
echo -e "${BLUE}📝 Test 4: Storing cat name again (frequency test - 2/3)${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: what is my cat name?",
      "bot: Your cat is კოტე"
    ]
  }' | jq
echo ""

# Test 5: Store cat name third time (frequency+++)
echo -e "${BLUE}📝 Test 5: Storing cat name third time (frequency test - 3/3)${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: my cat is კოტე",
      "bot: Yes, I remember კოტე"
    ]
  }' | jq
echo ""

# Test 6: Query Telegram (association test)
echo -e "${BLUE}🔍 Test 6: Query Telegram (should get ID + username via associations)${NC}"
echo "Query: telegram"
curl -s -X GET "$API_URL/api/query?q=telegram&association_depth=2" \
  -H "X-User-Id: $USER_ID" | jq
echo ""

# Test 7: Query cat name (frequency test)
echo -e "${BLUE}🔍 Test 7: Query cat name (should have frequency >= 3)${NC}"
echo "Query: cat name"
curl -s -X GET "$API_URL/api/query?q=cat%20name&association_depth=1" \
  -H "X-User-Id: $USER_ID" | jq
echo ""

# Test 8: List all memories
echo -e "${BLUE}📋 Test 8: List all memories${NC}"
MEMORY_COUNT=$(curl -s -X GET "$API_URL/api/list" \
  -H "X-User-Id: $USER_ID" | jq '.memories | length')
echo "Total memories: $MEMORY_COUNT"
echo ""

# Test 9: Autonomous reflection
echo -e "${BLUE}🧠 Test 9: Autonomous reflection (auto-link similar memories)${NC}"
curl -s -X POST "$API_URL/api/reflect" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{"threshold": 0.7}' | jq
echo ""

# Test 10: Query after reflection
echo -e "${BLUE}🔍 Test 10: Query after reflection (should have more connections)${NC}"
echo "Query: telegram"
curl -s -X GET "$API_URL/api/query?q=telegram&association_depth=2" \
  -H "X-User-Id: $USER_ID" | jq '.memories[] | {text: .text, frequency: .frequency, connections: .connections | length}'
echo ""

# Test 11: Graph view
echo -e "${BLUE}🕸️  Test 11: Graph representation${NC}"
NODES=$(curl -s -X GET "$API_URL/api/graph" \
  -H "X-User-Id: $USER_ID" | jq '.nodes | length')
EDGES=$(curl -s -X GET "$API_URL/api/graph" \
  -H "X-User-Id: $USER_ID" | jq '.edges | length')
echo "Graph: $NODES nodes, $EDGES edges"
echo ""

# Test 12: Export memories
echo -e "${BLUE}💾 Test 12: Export memories${NC}"
EXPORT_FILE="/tmp/naoko_memory_export_${USER_ID}.json"
curl -s -X GET "$API_URL/api/export" \
  -H "X-User-Id: $USER_ID" > "$EXPORT_FILE"
echo "Exported to: $EXPORT_FILE"
echo "Export size: $(du -h $EXPORT_FILE | cut -f1)"
echo ""

# Test 13: Store work-related info
echo -e "${BLUE}📝 Test 13: Storing work-related info${NC}"
curl -s -X POST "$API_URL/api/store" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{
    "batch": [
      "user: my boss email is boss@company.com",
      "bot: I will remember your boss email"
    ]
  }' | jq
echo ""

# Test 14: Multi-topic query
echo -e "${BLUE}🔍 Test 14: Multi-topic query${NC}"
echo "Query: my information"
curl -s -X GET "$API_URL/api/query?q=my%20information&association_depth=2" \
  -H "X-User-Id: $USER_ID" | jq '.memories | length'
echo " memories found"
echo ""

# Test 15: Deduplication
echo -e "${BLUE}🔗 Test 15: Semantic deduplication${NC}"
curl -s -X POST "$API_URL/api/dedup" \
  -H "Content-Type: application/json" \
  -H "X-User-Id: $USER_ID" \
  -d '{"threshold": 0.92, "use_ai": false}' | jq
echo ""

# Summary
echo ""
echo -e "${GREEN}========================================${NC}"
echo -e "${GREEN}✅ All tests completed!${NC}"
echo -e "${GREEN}========================================${NC}"
echo ""
echo "📊 Summary:"
echo "  - Memories stored: $MEMORY_COUNT+"
echo "  - Graph nodes: $NODES"
echo "  - Graph edges: $EDGES"
echo "  - Export: $EXPORT_FILE"
echo ""
echo "🌐 Web interface: $API_URL/"
echo ""
echo "Next steps:"
echo "  1. Check web UI: open $API_URL/ in browser"
echo "  2. Integrate with NAOKO-CORE (see engine_integration.rs)"
echo "  3. Run NAOKO with agent_memory backend"
echo ""
