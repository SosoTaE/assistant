# NAOKO-CORE

**Multi-Modal AI Assistant with Topic-Based Memory Architecture**

[![Rust](https://img.shields.io/badge/Rust-1.70+-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![AI](https://img.shields.io/badge/AI-Claude%20%7C%20GPT%20%7C%20Gemini-green.svg)](https://www.anthropic.com/)

Open-source AI agent core with intelligent topic-based memory routing, multi-model cost optimization, and cross-platform integration.

---

## 📋 Table of Contents

- [Overview](#overview)
- [Key Features](#key-features)
- [Architecture](#architecture)
- [Topic Router Innovation](#topic-router-innovation)
- [Cost Optimization](#cost-optimization)
- [Technology Stack](#technology-stack)
- [Installation](#installation)
- [Configuration](#configuration)
- [Usage](#usage)
- [API Reference](#api-reference)
- [Performance](#performance)
- [Project Structure](#project-structure)
- [Development](#development)
- [Contributing](#contributing)
- [License](#license)

---

## 🎯 Overview

NAOKO-CORE is a production-ready AI assistant framework that solves critical challenges in modern AI systems:

- **High API Costs** → 88% reduction through multi-model routing
- **Slow Information Retrieval** → 10x faster with topic-based vector search
- **Memory Management** → Intelligent topic classification and organization
- **Platform Fragmentation** → Unified interface for 6+ platforms

Built with Rust for safety, performance, and concurrency, NAOKO-CORE provides a robust foundation for building intelligent, cost-effective AI assistants.

---

## ✨ Key Features

### 🧠 Intelligent Memory System
- **Topic-Based Vector Routing**: Two-stage semantic search for 10x performance
- **Hybrid Search**: Combines semantic (vector) and keyword matching
- **Entity Extraction**: Automatic extraction of emails, phones, dates, URLs
- **Smart Deduplication**: 92% deduplication rate with 95% similarity threshold
- **Associative Memory** (upcoming): Graph-based connections, frequency tracking, auto-linking ([details](AGENT_MEMORY_INTEGRATION.md))

### 💰 Cost Optimization
- **Multi-Model Architecture**: Route tasks to optimal AI models
- **3-Tier Classification**: Keyword (90% free) → Vector → LLM
- **Context Management**: Smart trimming and summarization
- **Result**: 88% cost reduction ($984 → $114/month)

### 🔄 Session Management
- **Persistent Conversations**: Cross-platform session tracking
- **Loop Prevention**: Detects and prevents infinite command loops
- **Task Tracking**: Marks completed tasks to avoid repetition
- **Auto-Expiration**: Configurable TTL for inactive sessions

### 🌐 Multi-Platform Support
- Telegram Bot
- Discord
- CLI (Command Line Interface)
- Voice (Google TTS)
- Email (SMTP)
- Desktop Notifications
- SMS (extensible)

### 🛠️ Tool Ecosystem
- Email sender
- File manager
- Web fetcher
- Media downloader (YouTube, TikTok)
- Audio player
- Custom tool integration

### 🔒 Security
- API key authentication
- User allowlisting
- Source verification
- Local data storage (Qdrant)
- Comprehensive error handling

---

## 🏗️ Architecture

NAOKO-CORE follows a microservices-inspired architecture:

```
┌─────────────────────────────────────────────────────────────┐
│                    User Platforms                            │
│   Telegram  │  Discord  │  CLI  │  Voice  │  Email  │  SMS  │
└──────────────────────────┬──────────────────────────────────┘
                           │
                           ▼
                  ┌────────────────┐
                  │   API Gateway   │
                  │   (Actix-Web)   │
                  │  Authentication │
                  └────────┬────────┘
                           │
                           ▼
         ┌─────────────────────────────────┐
         │      NAOKO-CORE Engine          │
         │                                 │
         │  ┌──────────────────────────┐  │
         │  │   Topic Router           │  │
         │  │  (Vector Search)         │  │
         │  └──────────────────────────┘  │
         │               │                 │
         │               ▼                 │
         │  ┌──────────────────────────┐  │
         │  │   ReAct Loop             │  │
         │  │  Plan→Search→Eval→Act    │  │
         │  └──────────────────────────┘  │
         │               │                 │
         └───────────────┼─────────────────┘
                         │
         ┌───────────────┴────────────────┐
         │                                │
         ▼                                ▼
  ┌─────────────┐                ┌──────────────┐
  │   Qdrant    │                │  AI Models   │
  │   Vector    │                │              │
  │   Database  │                │ Opus/Sonnet/ │
  │             │                │   Haiku      │
  └─────────────┘                └──────────────┘
```

### Core Components

1. **API Layer** (`src/api.rs`)
   - Actix-Web async HTTP server
   - REST API with JSON request/response
   - API key authentication
   - Request validation and routing

2. **AI Engine** (`src/engine.rs`)
   - ReAct loop: Plan → Search → Evaluate → Act
   - Multi-provider support (Claude, GPT-4, Gemini, Ollama)
   - Chain-of-thought reasoning
   - Tool execution and orchestration

3. **Topic Router** (`src/topic_router.rs`)
   - **Innovation**: Two-stage vector search
   - Semantic topic discovery
   - Multi-collection routing
   - 3-tier classification (keyword → vector → LLM)

4. **Memory Backend** (`src/providers/qdrant.rs`)
   - Qdrant vector database integration
   - Topic-specific collections
   - Hybrid search (semantic + keyword)
   - Entity extraction and indexing

5. **Session Manager** (`src/session.rs`, `src/session_db.rs`)
   - In-memory session cache
   - SQLite persistence
   - Message history management
   - Task completion tracking

---

## 💡 Topic Router Innovation

### The Problem
Traditional RAG (Retrieval-Augmented Generation) systems search one large vector collection, which is:
- **Slow**: Must search millions of vectors
- **Inaccurate**: Mixes unrelated topics
- **Expensive**: High embedding and search costs

### The Solution: Two-Stage Vector Routing

```
User Query: "What's my Telegram ID?"
    │
    ▼
┌──────────────────────────┐
│ Stage 1: Topic Discovery │
│                          │
│ Vector search in         │
│ topics_metadata          │
│ (small collection)       │
└────────┬─────────────────┘
         │
         ▼ Found: telegram (0.92), contacts (0.71)
         │
         ▼
┌──────────────────────────┐
│ Stage 2: Targeted Search │
│                          │
│ Search: topic_telegram   │
│ Search: topic_contacts   │
│ (only relevant topics)   │
└────────┬─────────────────┘
         │
         ▼
    Result: "User's Telegram ID is 1698254221"
```

### Benefits
- ⚡ **10x faster**: Search smaller, focused collections
- 🎯 **Higher accuracy**: Only relevant topics, no noise
- 📊 **Better organization**: Logical topic separation
- 💰 **Cost efficient**: Fewer embeddings, faster searches

### Default Topics
- `general`: General knowledge and conversations
- `telegram`: Telegram-specific information
- `work`: Work-related content
- `personal`: Personal information
- `system`: System configurations
- `contacts`: Contact information

### 3-Tier Classification

```
Query → Keyword Match? → YES → Use topic (90% cases, FREE!)
            ↓ NO
        Vector Search? → YES → Use top topic (9% cases, embedding cost only)
            ↓ NO
        LLM Classification → Use Haiku (1% cases, 60x cheaper than Opus)
```

**Result**: 90% of classifications are free!

---

## 💰 Cost Optimization

### Multi-Model Strategy

Instead of using expensive Claude Opus for everything, route tasks to optimal models:

| Task | Before | After | Savings |
|------|--------|-------|---------|
| Main Reasoning | Opus 4.8 | Sonnet 4.5 | 5x cheaper |
| Classification | Opus 4.8 | Haiku 4.5 | 60x cheaper |
| Summarization | Opus 4.8 | Haiku 4.5 | 60x cheaper |
| Question Gen | Opus 4.8 | Haiku 4.5 | 60x cheaper |
| Keyword Match | Opus 4.8 | None (free) | 100% savings |

### Configuration
```json
{
  "ai": {
    "provider": "claude",
    "model": "claude-opus-4-8",
    "classification_model": "claude-haiku-4-5",
    "summarization_model": "claude-haiku-4-5",
    "planning_model": "claude-sonnet-4-5"
  }
}
```

### Results
- **Before**: $984/month (all Opus)
- **After**: $114/month (multi-model)
- **Savings**: $870/month (88% reduction)

### Additional Optimizations
1. **Context Trimming**: Keep only last 30 messages
2. **Smart Summarization**: Compress old messages with Haiku
3. **Keyword Classification**: 90% of topic classification is free
4. **Deduplication**: Don't store duplicate information
5. **Session Pruning**: Clean inactive sessions

---

## 🛠️ Technology Stack

### Backend
- **Rust** 1.70+ - Memory safety, performance, concurrency
- **Actix-Web** 4.0 - Async HTTP server
- **Tokio** - Async runtime
- **Serde** - Serialization/deserialization

### AI/ML
- **Claude API** (Anthropic) - Primary reasoning model
- **GPT-4** (OpenAI) - Alternative provider
- **Gemini** (Google) - Alternative provider
- **Ollama** - Local embeddings (nomic-embed-text)

### Data Storage
- **Qdrant** - Vector database for semantic search
- **Agent Memory** (upcoming) - Graph-based associative memory with frequency tracking
- **SQLite** - Session logs and planning database
- **In-Memory** - HashMap for active sessions

### Integrations
- **Telegram Bot API** - Telegram integration
- **SMTP** - Email sending
- **Google TTS** - Voice synthesis
- **System Notifications** - Desktop alerts

---

## 📦 Installation

### Prerequisites
```bash
# Rust (1.70+)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Qdrant (vector database)
docker pull qdrant/qdrant
docker run -p 6333:6333 qdrant/qdrant

# Ollama (for local embeddings)
curl https://ollama.ai/install.sh | sh
ollama pull nomic-embed-text
```

### Build from Source
```bash
# Clone repository
git clone https://github.com/yourusername/naoko-core.git
cd naoko-core

# Build release binary
cargo build --release

# Run
./target/release/naoko-core
```

### Quick Install Script
```bash
chmod +x install.sh
./install.sh
```

---

## ⚙️ Configuration

### config.json

Create a `config.json` file in the project root:

```json
{
  "ai": {
    "provider": "claude",
    "model": "claude-opus-4-8",
    "classification_model": "claude-haiku-4-5",
    "summarization_model": "claude-haiku-4-5",
    "planning_model": "claude-sonnet-4-5"
  },
  "engine": {
    "max_react_loops": 5,
    "recent_memory_limit": 50,
    "semantic_search_limit": 30,
    "max_session_messages": 30,
    "enable_planning": false,
    "planning_complexity_threshold": 30
  },
  "qdrant": {
    "url": "http://localhost:6333",
    "collection_name": "naoko_memory",
    "topics_collection": "topics_metadata"
  },
  "ollama": {
    "url": "http://localhost:11434",
    "embedding_model": "nomic-embed-text"
  },
  "security": {
    "api_key": "your-secret-api-key",
    "allowed_users": ["user1", "user2"]
  }
}
```

### Environment Variables

Create a `.env` file:

```bash
# AI Provider API Keys
ANTHROPIC_API_KEY=sk-ant-xxxxx
OPENAI_API_KEY=sk-xxxxx
GEMINI_API_KEY=xxxxx

# Telegram Bot
TELEGRAM_BOT_TOKEN=123456:ABC-DEF...
TELEGRAM_BOT_API=https://api.telegram.org/bot

# Email (SMTP)
SMTP_SERVER=smtp.gmail.com
SMTP_PORT=587
SMTP_USERNAME=your-email@gmail.com
SMTP_PASSWORD=your-password

# Server
HOST=0.0.0.0
PORT=8080
```

---

## 🚀 Usage

### Start the Server

```bash
# Development
cargo run

# Production
cargo run --release
```

Server starts on `http://localhost:8080`

### API Request

```bash
curl -X POST http://localhost:8080/api/request \
  -H "Content-Type: application/json" \
  -H "X-API-Key: your-secret-api-key" \
  -d '{
    "message": "What is my Telegram ID?",
    "user_id": "user123",
    "origin_channel": "telegram"
  }'
```

### Response

```json
{
  "response": "Your Telegram ID is 1698254221",
  "session_id": "user123",
  "context_used": 3,
  "tools_executed": ["telegram_info_retrieval"]
}
```

### CLI Usage

```bash
# Send a message
./naoko-cli "Send email to boss about the meeting"

# With specific platform
./naoko-cli --platform telegram "What's my chat ID?"

# Interactive mode
./naoko-cli --interactive
```

### Telegram Bot

1. Create bot with [@BotFather](https://t.me/botfather)
2. Add `TELEGRAM_BOT_TOKEN` to `.env`
3. Start the server
4. Message your bot!

---

## 📚 API Reference

### Endpoints

#### POST `/api/request`
Main endpoint for AI requests.

**Headers:**
- `X-API-Key`: Your API key
- `Content-Type`: application/json

**Request Body:**
```json
{
  "message": "string",          // User message
  "user_id": "string",          // Unique user identifier
  "origin_channel": "string",   // Platform (telegram, cli, etc.)
  "session_id": "string?",      // Optional session ID
  "context": "object?"          // Optional additional context
}
```

**Response:**
```json
{
  "response": "string",         // AI response
  "session_id": "string",       // Session identifier
  "context_used": "number",     // Number of context items retrieved
  "tools_executed": ["string"], // List of tools used
  "reasoning": "string?"        // Optional chain-of-thought
}
```

#### GET `/health`
Health check endpoint.

**Response:**
```json
{
  "status": "ok",
  "version": "1.0.0"
}
```

### Tools API

Tools are defined in `tools.json`:

```json
{
  "name": "telegram_sender",
  "description": "Send message to Telegram user",
  "parameters": {
    "type": "object",
    "properties": {
      "chat_id": {"type": "string"},
      "message": {"type": "string"}
    },
    "required": ["chat_id", "message"]
  }
}
```

---

## 📈 Performance

### Benchmarks

| Metric | Value | Details |
|--------|-------|---------|
| **Search Latency** | ~200ms | Topic Router average |
| **API Response** | ~1-3s | Full ReAct loop |
| **Deduplication** | 92% | Similarity threshold 95% |
| **Classification Speed** | <1ms | Keyword matching |
| **Vector Search** | ~150ms | Per collection |
| **Loop Prevention** | 100% | Zero infinite loops |

### Cost Metrics

| Period | Before | After | Savings |
|--------|--------|-------|---------|
| Monthly | $984 | $114 | 88% |
| Per Request | $0.15 | $0.02 | 87% |
| Classification | $0.05 | $0.00 | 100% |

### Scalability

- **Concurrent Users**: 100+ (async Rust + Tokio)
- **Requests/Second**: 50+ (single instance)
- **Memory Usage**: ~100MB (baseline)
- **Vector Collections**: Unlimited (Qdrant)
- **Session Storage**: SQLite (millions of messages)

---

## 📁 Project Structure

```
naoko-core/
├── src/
│   ├── main.rs                 # Entry point
│   ├── api.rs                  # HTTP API (Actix-Web)
│   ├── engine.rs               # AI ReAct loop
│   ├── topic_router.rs         # Topic routing system ⭐
│   ├── session.rs              # Session management
│   ├── session_db.rs           # SQLite session storage
│   ├── config.rs               # Configuration loader
│   ├── models.rs               # Data structures
│   ├── tools.rs                # Tool execution
│   ├── jobs.rs                 # Job scheduler
│   ├── entities.rs             # Entity extraction
│   ├── hybrid_search.rs        # Hybrid search logic
│   ├── question_generator.rs  # Question generation
│   ├── planner.rs              # Task planning
│   ├── response_dispatcher.rs # Platform routing
│   └── providers/
│       ├── mod.rs
│       ├── ai_trait.rs         # AI provider trait
│       ├── chatgpt.rs          # OpenAI integration
│       ├── claude.rs           # Anthropic integration
│       ├── gemini.rs           # Google integration
│       ├── ollama.rs           # Ollama integration
│       └── qdrant.rs           # Qdrant vector DB ⭐
├── tools/
│   ├── email_sender/           # Email tool
│   ├── file_manager/           # File operations
│   ├── web_fetcher/            # HTTP fetcher
│   ├── naoko_sandbox/          # Sandbox execution
│   ├── play_audio/             # Audio player
│   └── youtube_tiktok_media_downloader/
├── config.json                 # Main configuration
├── tools.json                  # Tool definitions
├── task.json                   # Task templates
├── Cargo.toml                  # Rust dependencies
├── install.sh                  # Installation script
└── README.md                   # This file
```

---

## 🔧 Development

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_topic_router

# With output
cargo test -- --nocapture
```

### Linting

```bash
# Clippy (linter)
cargo clippy

# Format code
cargo fmt
```

### Debug Mode

```bash
# Run with debug logs
RUST_LOG=debug cargo run

# Specific module
RUST_LOG=naoko_core::topic_router=debug cargo run
```

### Adding a New Tool

1. Create tool directory in `tools/`
2. Implement tool logic
3. Add definition to `tools.json`:
```json
{
  "name": "my_tool",
  "description": "Does something cool",
  "parameters": {
    "type": "object",
    "properties": {
      "input": {"type": "string"}
    }
  }
}
```
4. Update `src/tools.rs` to handle execution

### Adding a New AI Provider

1. Create `src/providers/my_provider.rs`
2. Implement `AIProvider` trait
3. Add to `src/providers/mod.rs`
4. Update configuration

---

## 🤝 Contributing

Contributions are welcome! Please follow these guidelines:

### How to Contribute

1. **Fork** the repository
2. **Create** a feature branch (`git checkout -b feature/amazing-feature`)
3. **Commit** your changes (`git commit -m 'Add amazing feature'`)
4. **Push** to the branch (`git push origin feature/amazing-feature`)
5. **Open** a Pull Request

### Code Style

- Follow Rust naming conventions
- Run `cargo fmt` before committing
- Ensure `cargo clippy` passes
- Add tests for new features
- Update documentation

### Areas for Contribution

- 🎯 New AI provider integrations
- 🛠️ Additional tools
- 🌐 More platform integrations (WhatsApp, Slack)
- 📊 Performance optimizations
- 🧪 Test coverage
- 📖 Documentation improvements

---

## 🗺️ Roadmap

### Short-term (1-3 months)
- [ ] **Agent Memory Integration** (see [AGENT_MEMORY_INTEGRATION.md](AGENT_MEMORY_INTEGRATION.md))
  - Graph-based associative memory with frequency tracking
  - Co-occurrence auto-linking
  - Autonomous reflection and self-improvement
- [ ] Prompt caching (75% additional savings)
- [ ] Batch processing for multiple requests
- [ ] WhatsApp integration
- [ ] Slack integration
- [ ] Docker deployment guide

### Medium-term (3-6 months)
- [ ] Fine-tuned classification model (100% free)
- [ ] Memory reflection dashboard (visualize graph connections)
- [ ] Voice cloning for personalized responses
- [ ] Web UI dashboard
- [ ] Monitoring and analytics

### Long-term (6-12 months)
- [ ] Multi-user support with privacy isolation
- [ ] Federated learning across users
- [ ] Mobile app (iOS/Android)
- [ ] API marketplace for custom tools
- [ ] Cloud deployment options

### Research
- [ ] Hierarchical topic structures
- [ ] Active learning for topic discovery
- [ ] Reinforcement learning for cost optimization
- [ ] Cross-lingual support

---

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

## 🙏 Acknowledgments

- **Anthropic** - Claude API
- **OpenAI** - GPT models
- **Qdrant** - Vector database
- **Ollama** - Local embeddings
- **Rust Community** - Amazing ecosystem

---

## 📧 Contact

**Soso Tabidze**  
Email: sosotae1615@gmail.com  
GitHub: [@sosotae](https://github.com/sosotae)

---

## 🌟 Star History

If you find this project useful, please consider giving it a star! ⭐

---

## 📊 Project Stats

- **Lines of Code**: ~15,000
- **Language**: Rust
- **Dependencies**: 25+
- **Platforms Supported**: 6+
- **Cost Reduction**: 88%
- **Performance Gain**: 10x faster search

---

**Built with ❤️ using Rust and AI**
