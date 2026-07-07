#!/bin/bash
# Interactive Question Generation Demo
# Shows how NAOKO generates intelligent questions

echo "╔═══════════════════════════════════════════════════════╗"
echo "║     NAOKO Question Generation - Live Demo            ║"
echo "╚═══════════════════════════════════════════════════════╝"
echo ""

# Check if API keys are set
if [ -z "$CLAUDE_API_KEY" ]; then
    echo "❌ ERROR: CLAUDE_API_KEY not set"
    echo "   Please set it: export CLAUDE_API_KEY='your-key'"
    exit 1
fi

echo "🔧 Starting NAOKO with question generation enabled..."
echo ""

# Build the example
cargo build --example test_question_generation 2>&1 | grep -E "(Compiling|Finished)"

echo ""
echo "Running demo scenarios..."
echo ""

# Run the demo
cargo run --example test_question_generation

echo ""
echo "═══════════════════════════════════════════════════════"
echo ""
echo "💡 What just happened?"
echo ""
echo "1. NAOKO analyzed each request for missing information"
echo "2. Generated specific questions with context"
echo "3. Provided search keywords for memory lookup"
echo "4. Marked which questions are required vs optional"
echo ""
echo "In production, NAOKO would:"
echo "  ✅ Search memory FIRST using keywords"
echo "  ✅ Only ask questions if not found"
echo "  ✅ Store your answers for future use"
echo ""
echo "Try it yourself with: cargo run --example test_question_generation"
echo ""
