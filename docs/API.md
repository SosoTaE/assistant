# NAOKO-CORE — API Documentation

> Rust-based AI Agent Orchestration Core for Arch Linux.
> Built on `actix-web`, `tokio`, `reqwest` and `qdrant-client`.

**Companion document:** [`CONFIG.md`](./CONFIG.md) — runtime configuration authoring guide.

---

## 1. Overview

NAOKO-CORE is a long-running daemon that exposes a single HTTP trigger endpoint and internally drives a multi-provider AI "ReAct" loop (Plan → Search → Evaluate → Act). **As of the latest version, the endpoint is secured with API-key authentication and identity allowlisting.**

Architectural flow:

```
 ┌──────────────┐   POST /api/trigger + X-API-Key   ┌───────────────────┐
 │  Caller      │ ─────────────────────────────────▶│  actix-web HTTP   │
 │  (Discord,   │                                    │  Server (api.rs)  │
 │   CLI, cron) │  ◀──── 401/403/202/500 ──────────│  ─ API key check  │
 └──────────────┘                                    │  ─ Allowlist gate │
                                                     └─────────┬─────────┘
                                                               │ mpsc::Sender<TriggerEvent>
                                                               ▼
                                                 ┌─────────────────────────┐
                                                 │  naoko_core_loop        │
                                                 │  (engine.rs)            │
                                                 │  ─ config-driven AI     │
                                                 │  ─ Qdrant memory recall │
                                                 │  ─ Tool/Job dispatch    │
                                                 └────────────┬────────────┘
                                                              │ HTTP
                                                              ▼
                                                 ┌─────────────────────────┐
                                                 │  Go Job Scheduler       │
                                                 │  (configurable URL)     │
                                                 └─────────────────────────┘
```

Core entry point: `src/main.rs:14` — loads `config.json`, boots HTTP server on `0.0.0.0:8080`, and spawns the engine loop with the config.

---

## 2. Configuration System

**Primary config:** `config.json` at project root (loaded once at startup by `src/main.rs:17`).
**Secrets:** `.env` file (loaded via `dotenv`).

See **[`CONFIG.md`](./CONFIG.md)** for full authoring guide. Brief overview:

```json
{
  "ai": {
    "provider": "gemini",           // gemini | chatgpt | claude | ollama
    "model": "gemini-1.5-flash"
  },
  "auth": {
    "api_key_env": "NAOKO_API_KEY",  // env var name (not the secret itself)
    "allowed_user_ids": ["SosoTaE"],
    "allowed_sources":  ["cli", "discord"],
    "allowed_emails":   ["sosotae1615@gmail.com"]
  },
  "services": {
    "ollama_url": "http://localhost:11434",
    "qdrant_url": "http://localhost:6334",
    "qdrant_collection": "naoko_memory",
    "qdrant_vector_size": 1024,
    "scheduler_url": "http://localhost:3000"
  },
  "engine": {
    "max_react_loops": 10,
    "job_poll_retries": 5,
    "job_poll_interval_secs": 2,
    "recent_memory_limit": 100
  }
}
```

---

## 3. Required Environment Variables

Loaded via `dotenv` inside `src/engine.rs:192` and `src/api.rs:17`.

| Variable | Purpose | Used by |
|---|---|---|
| `OPENAI_API_KEY` | ChatGPT provider credentials | `engine.rs:195` (if `provider: "chatgpt"`) |
| `GEMINI_API_KEY` | Google Gemini credentials | `engine.rs:196` (if `provider: "gemini"`) |
| `CLAUDE_API_KEY` | Anthropic Claude credentials | `engine.rs:198` (if `provider: "claude"`) |
| `JOB_SCHEDULER_API_KEY` | Auth token for Go worker pool | `engine.rs:197`, `jobs.rs:32` |
| `NAOKO_API_KEY` | **Shared secret for HTTP `/api/trigger` auth** | `api.rs:17` (constant-time check) |

**Note:** Only the provider-specific API key matching `config.ai.provider` is required at runtime. If you set `"provider": "ollama"`, OpenAI/Gemini/Claude keys can be omitted (though `expect()` at `engine.rs:195-198` will still panic if missing — this is a known rough edge).

External services expected to be running (URLs configurable in `config.json`):
- **Ollama** — embeddings via `qwen3-embedding:0.6b` (hardcoded model, configurable URL)
- **Qdrant** — vector memory (collection name, size, URL all configurable)
- **Go Scheduler API** — job execution backend (URL configurable)

---

## 4. Public HTTP API

### 4.1 `POST /api/trigger`

Defined at `src/api.rs:8` (`handle_trigger`).
Secured endpoint that enforces **two sequential gates** before handing a task to the internal engine.

#### Request

- **Method:** `POST`
- **URL:** `http://<host>:8080/api/trigger`
- **Headers:**
  - `Content-Type: application/json` (required)
  - `X-API-Key: <NAOKO_API_KEY>` (required, constant-time compared against env var)
- **Body (`TriggerPayload`, `src/models.rs:34`):**

```json
{
  "source":  "string",  // origin label, e.g. "discord", "cli", "cron"
  "user_id": "string",  // caller identifier
  "message": "string",  // free-text instruction for the agent
  "email":   "string"   // (optional) caller email
}
```

| Field | Type | Required | Description |
|---|---|---|---|
| `source` | string | yes | Identifies the upstream channel; injected into the prompt as IMMEDIATE CONTEXT. Checked against `config.auth.allowed_sources`. |
| `user_id` | string | yes | Logical user/session identifier. Checked against `config.auth.allowed_user_ids`. |
| `message` | string | yes | Natural-language task for the AI agent. |
| `email` | string | no | Caller email. If present, checked against `config.auth.allowed_emails`. |

#### Authentication & Authorization Flow

1. **API-key gate** (`api.rs:17-48`)
   - Extract `X-API-Key` header.
   - Compare against `std::env::var(config.auth.api_key_env)` using constant-time `subtle::ConstantTimeEq`.
   - Missing/wrong key → `401 Unauthorized`.
   - Env var not set → `500 Internal Server Error` (server misconfig).

2. **Identity allowlist gate** (`api.rs:51-60`, calls `config.rs:Config::is_authorized`)
   - OR-semantics: passes if **any** of these is true:
     - `user_id ∈ config.auth.allowed_user_ids`
     - `source ∈ config.auth.allowed_sources`
     - `email.is_some() && email ∈ config.auth.allowed_emails`
   - Empty lists = deny-by-default.
   - Not authorized → `403 Forbidden`.

3. **Enqueue** (`api.rs:63-79`)
   - Convert `TriggerPayload` → `TriggerEvent`.
   - Send to mpsc channel.
   - Success → `202 Accepted`.
   - Channel failure → `500 Internal Server Error`.

#### Response

| Status | Body | Meaning |
|---|---|---|
| `202 Accepted` | `{"status":"success","detail":"Task handed over to Naoko Core"}` | Both gates passed; task enqueued. |
| `401 Unauthorized` | `{"status":"error","detail":"Invalid or missing API key"}` | `X-API-Key` header missing or wrong. |
| `403 Forbidden` | `{"status":"error","detail":"Identity not allowlisted"}` | API key valid but identity not in any allowlist. |
| `500 Internal Server Error` | `{"status":"error","detail":"Server misconfiguration: API key not set"}` | `NAOKO_API_KEY` env var not set on host. |
| `500 Internal Server Error` | *(empty body)* | mpsc channel send failed (engine dead). |

#### Example

Minimal call (identity via `user_id`):
```bash
curl -X POST http://localhost:8080/api/trigger \
  -H 'Content-Type: application/json' \
  -H 'X-API-Key: <your-NAOKO_API_KEY-value>' \
  -d '{
    "source": "cli",
    "user_id": "SosoTaE",
    "message": "Check disk usage and tell me if /home is above 80%."
  }'
```

With email-based identity:
```bash
curl -X POST http://localhost:8080/api/trigger \
  -H 'Content-Type: application/json' \
  -H 'X-API-Key: <your-NAOKO_API_KEY-value>' \
  -d '{
    "source": "webhook",
    "user_id": "anon",
    "email": "sosotae1615@gmail.com",
    "message": "Summarize today's logs."
  }'
```

> **Breaking change:** Pre-config versions accepted unauthenticated requests. Now, missing `X-API-Key` → `401`. Clients must be updated.

---

## 5. Internal Data Model

All structures are defined in `src/models.rs`.

### 5.1 `TriggerPayload` (`src/models.rs:34`)
```rust
pub struct TriggerPayload {
    pub source: String,
    pub user_id: String,
    pub message: String,
    #[serde(default)]
    pub email: Option<String>,  // NEW: optional identity field
}
```
Incoming HTTP body — see §4.1.

### 5.2 `TriggerEvent` (`src/models.rs:43`)
```rust
pub struct TriggerEvent {
    pub source: String,
    pub user_id: String,
    pub message: String,
    pub email: Option<String>,  // NEW
}
```
Internal mpsc message; mirrors `TriggerPayload`.

### 5.3 `Message` (`src/models.rs:12`)
```rust
{ role: String, content: String }
```
Roles used internally: `system`, `user`, `assistant`. Each provider translates these to its own dialect.

### 5.4 `ChatRequest` (`src/models.rs:5`)
```rust
{ model: String, messages: Vec<Message>, stream: bool }
```
The unified payload passed to every `AiProvider`. `model` is now pulled from `config.ai.model` at `engine.rs:277`.

### 5.5 `ChatResponse` (`src/models.rs:18`)
```rust
{ message: Message }
```

### 5.6 `EmbedRequest` / `EmbedResponse` (`src/models.rs:23`, `:29`)
Used by Ollama for vector embeddings (`Vec<f32>`).

### 5.7 `AiResponse` (the "Response Envelope", `src/models.rs:51`)
The schema the LLM **must** emit. Parsed by `engine::naoko_core_loop` at `src/engine.rs:292`.

```json
{
  "user_message":    "string | null",
  "context_queries": ["string", "..."] ,
  "tool_call": {
    "name": "dispatch_task",
    "args": {
      "command":  "string",
      "schedule": { "...": "see §7" }
    }
  },
  "status": "complete | needs_context | needs_followup | waiting_for_user"
}
```

| Status | Meaning |
|---|---|
| `complete` | Loop ends, memory is flushed to Qdrant. |
| `needs_context` | Engine performs additional Qdrant queries from `context_queries`. |
| `needs_followup` | Engine re-enters loop after a tool result is appended to history. |
| `waiting_for_user` | Loop ends until next external trigger. |

### 5.8 `JobPayload` (`src/models.rs:59`)
Payload sent to the Go scheduler:
```json
{ "name": "AI Task - HH:MM:SS", "command": "<bash>", "schedule": { ... } }
```

### 5.9 `HistoryResponse` / `ExecutionRecord` (`src/models.rs:67`, `:73`)
Expected shape of the Go scheduler's history endpoint.

### 5.10 `Tool` (`src/models.rs:83`)
Loaded from `tools.json` at startup (`engine.rs:234`):
```rust
{ name, executable, tag, description, args: Option<Vec<String>> }
```

### 5.11 `LinkedChunk` (`src/models.rs:92`)
Internal struct for paragraph-level linked-list chunking before Qdrant upsert (currently unused in `engine.rs`; exists in `tools.rs:171`).

---

## 6. Configuration Module (`src/config.rs`)

**NEW:** Runtime configuration structs. Loaded once at startup.

```rust
pub struct Config {
    pub ai: AiConfig,
    pub auth: AuthConfig,
    pub services: ServicesConfig,
    pub engine: EngineConfig,
}
```

| Method | Purpose |
|---|---|
| `Config::load(path) -> Result<Arc<Config>, ...>` | Reads JSON from disk, parses with `serde_json`, wraps in `Arc` for cheap cloning. |
| `Config::is_authorized(source, user_id, email) -> bool` | OR-semantics allowlist check. Used by `api.rs:51`. |

See **[`CONFIG.md`](./CONFIG.md)** for field-by-field documentation.

---

## 7. Provider Abstraction (`AiProvider` trait)

Defined at `src/providers/ai_trait.rs:5`.

```rust
#[async_trait]
pub trait AiProvider {
    async fn send_chat(&self, payload: ChatRequest)
        -> Result<ChatResponse, Box<dyn std::error::Error>>;
    async fn get_embedding(&self, text: String)
        -> Result<Vec<f32>, anyhow::Error>;
}
```

### 7.1 Dynamic Provider Selection (NEW)

The engine no longer hardcodes Gemini. It reads `config.ai.provider` and dispatches via an `ActiveProvider` enum (`engine.rs:21-37`) to avoid `dyn Trait + Send + Sync` issues with `async_trait`.

```rust
enum ActiveProvider {
    Gemini(Arc<GeminiProvider>),
    ChatGPT(Arc<ChatGPTProvider>),
    Claude(Arc<ClaudeProvider>),
    Ollama(Arc<OllamaProvider>),
}
```

Mapping logic at `engine.rs:209-220`:
- `"gemini"` → `Gemini(gemini_builder)`
- `"chatgpt"` / `"openai"` / `"gpt"` → `ChatGPT(chatgpt_builder)`
- `"claude"` / `"anthropic"` → `Claude(claude_builder)`
- `"ollama"` → `Ollama(ollama_builder)`
- Unknown → startup error.

### 7.2 `OllamaProvider` (`src/providers/ollama.rs`)
- **Chat:** `POST {base}/api/chat` (raw `ChatRequest`).
- **Embeddings:** `POST {base}/api/embeddings` with model `qwen3-embedding:0.6b` (hardcoded at `ollama.rs:33`).
- **Base URL:** now configurable via `config.services.ollama_url` (passed at `engine.rs:200-203`).
- **Used for:** embedding model that powers all Qdrant memory (always Ollama, regardless of chat provider).

### 7.3 `ChatGPTProvider` (`src/providers/chatgpt.rs`)
- **Base URL:** `https://api.openai.com/v1`.
- **Auth:** `Authorization: Bearer <OPENAI_API_KEY>`.
- **Chat:** `POST /chat/completions` — picks `choices[0].message`.
- **Embeddings:** `POST /embeddings` with model `text-embedding-3-small`.

### 7.4 `ClaudeProvider` (`src/providers/claude.rs`)
- **Base URL:** `https://api.anthropic.com/v1`.
- **Headers:** `x-api-key`, `anthropic-version: 2023-06-01`.
- **Chat:** `POST /messages` (max_tokens = 4096).
- **Behavioral safeguards:**
  - Concatenates multiple `system` messages into a single `system` field.
  - Merges consecutive same-role messages (Claude requires alternation).
  - Pops trailing `assistant` message so the array ends in `user`.
- **Embeddings:** **not supported** — returns `anyhow::Error`.

### 7.5 `GeminiProvider` (`src/providers/gemini.rs`)
- **Base URL:** `https://generativelanguage.googleapis.com/v1beta`.
- **Header:** `x-goog-api-key: <GEMINI_API_KEY>`.
- **Chat:** `POST /models/{model}:generateContent`.
  - First `system` message becomes `systemInstruction`.
  - Subsequent `system` messages are downgraded to `user` (Gemini doesn't accept mid-conversation system messages).
  - Roles remapped: `assistant → model`.
  - Consecutive same-role messages are merged.
- **Embeddings:** `POST /models/text-embedding-004:embedContent` → returns `embedding.values`.

### 7.6 `QdrantProvider` (`src/providers/qdrant.rs`)

Memory backend, not an `AiProvider` (uses Ollama internally for embeddings).

| Method | Purpose |
|---|---|
| `new(url, collection, vector_size, ollama)` | Connect. Now called with config values at `engine.rs:227-232`. |
| `check_and_create()` | Creates the collection with cosine distance + a `timestamp` float index. |
| `save(content, bot)` | Splits text by `\n\n` paragraphs, embeds each chunk, attaches `prev_chunk_id` / `next_chunk_id` linked-list pointers and a shared `document_id`, then batch-upserts. |
| `search_data(query)` | Embeds the query, runs a top-50 cosine search (`score_threshold: 0.3`), then fetches any unfetched neighbor chunks by ID for context expansion. Returns a `History`. |
| `get_recent_memory(limit)` | Scrolls points ordered by `timestamp` descending. `limit` now configurable via `config.engine.recent_memory_limit` (default 100). |

`History::convert_to_history()` renders results as pseudo-XML:
```xml
<conversations>
  <user timestamp=... score=...>...</user>
  <naoko timestamp=... score=...>...</naoko>
</conversations>
```

---

## 8. Job Dispatch (`src/jobs.rs`)

The engine talks to an external Go scheduler. **NEW:** URLs and poll parameters now configurable.

### 8.1 `dispatch_job(command, schedule, api_key, scheduler_url)` (`src/jobs.rs:5`)

- **Signature change:** added `scheduler_url: &str` parameter.
- **Immediate execution** (`schedule == None`): `POST {scheduler_url}/api/execute`
- **Scheduled execution** (`schedule == Some(_)`): `POST {scheduler_url}/api/create/job`
- **Header:** `X-API-Key: <JOB_SCHEDULER_API_KEY>`
- **Body:** `JobPayload` (see §5.8).
- **Accepted statuses:** `200`, `201`, `202`. Anything else is returned as a `"SYSTEM ERROR: ..."` string (not an `Err`).

#### Schedule object

```json
{
  "years":    [2026],
  "months":   [1-12],
  "weekdays": [0-6],          // 0 = Sunday
  "times":    [ { "hour": 0-23, "minute": 0-59 } ]
}
```
Any omitted array is a wildcard. `schedule: null` means *run immediately*.

### 8.2 `get_job_history(job_id, api_key, scheduler_url)` (`src/jobs.rs:47`)

- **Signature change:** added `scheduler_url: &str` parameter.
- `GET {scheduler_url}/api/job/{job_id}/history`
- Returns formatted string:
  ```
  STATUS: <status>
  FINISHED AT: <Option<String>>
  OUTPUT:
  <stdout>
  ```
- Returns the literal `"STATUS: Job is pending..."` if `data` is empty.

### 8.3 `execute_and_poll_job` (`src/engine.rs:127`)

Wrapper used by the ReAct loop. **NEW:** poll parameters now configurable.

- **Signature:** `execute_and_poll_job(command, schedule, api_key, scheduler_url, poll_retries, poll_interval_secs)`
- **Behavior:**
  1. Calls `dispatch_job`.
  2. If scheduled → returns immediately.
  3. If immediate → polls `get_job_history` up to `poll_retries` times, sleeping `poll_interval_secs` between attempts.
  4. Returns a `SYSTEM RESULT: ...` string that is fed back to the LLM as a `system` message.

Configured via `config.engine.job_poll_retries` (default 5) and `config.engine.job_poll_interval_secs` (default 2).

---

## 9. The ReAct Engine (`engine::naoko_core_loop`)

Source: `src/engine.rs:188`. Runs as a Tokio task spawned by `main.rs:25`.

**Signature change:** now takes `config: Arc<Config>` (`engine.rs:190`).

### 9.1 Initialization
- Loads `.env` via `dotenv().ok()` (`engine.rs:192`).
- Reads all provider API keys from env (`engine.rs:195-198`).
- Instantiates all four AI providers with config-driven URLs (`engine.rs:200-206`).
- **Resolves active provider** from `config.ai.provider` into an `ActiveProvider` enum (`engine.rs:209-220`). Prints `🧠 Active AI provider: <provider> (model: <model>)` to stdout.
- Instantiates `QdrantProvider` with config values (`engine.rs:227-232`).
- Loads `tools.json` from CWD → `Vec<Tool>` (`engine.rs:234-235`).
- Builds the master prompt via `generate_master_prompt(&tools)` (`engine.rs:237-240`).
- Calls `client.check_and_create()` to ensure Qdrant collection exists (`engine.rs:242`).

### 9.2 Per-trigger lifecycle
For each `TriggerEvent` received on the mpsc channel (`engine.rs:245`):

1. Build message array:
   - `[system]` master prompt.
   - `[user]` Qdrant semantic search of the trigger message (`engine.rs:252`).
   - `[user] <lastConversation>` ⇐ `get_recent_memory(config.engine.recent_memory_limit)` (`engine.rs:253-256`).
   - `[user]` `IMMEDIATE CONTEXT: <source> REQUEST: <message>` (`engine.rs:261-266`).

2. Enter **ReAct loop** (`engine.rs:268-269`):
   - Max iterations now `config.engine.max_react_loops` (no longer hardcoded 10).
   - **Model string from config** (`engine.rs:277`): `model: config.ai.model.clone()`.
   - **Provider dispatch via enum** (`engine.rs:282`): `active_provider.send_chat(payload).await?`.
   - `tools::make_content_clean` strips Markdown code fences from the response (`engine.rs:283`).
   - Parses into `AiResponse` (`engine.rs:292`); on parse failure, the error is fed back as a `system` message and the loop retries.
   - For each `context_queries` entry → Qdrant `search_data` → appended as `[user] query context: ...` (`engine.rs:308-312`).
   - If `tool_call.name == "dispatch_task"` → `execute_and_poll_job` with config-driven URLs and poll params (`engine.rs:329-336`) and append result as `[system]`.
   - Branch on `status` (see §5.7) (`engine.rs:343-360`).

3. After the loop, every message except the first three is persisted via `QdrantProvider::save`, skipping `query context:`-prefixed entries and the boilerplate `"Followup requested. Please proceed."` marker (`engine.rs:365-376`).

### 9.3 The Master Prompt

`generate_master_prompt` (`engine.rs:39`) injects:
- `{tools}` — bulleted list from `tools.json`.
- `{time}` — current local time (`%A, %Y-%m-%d %H:%M:%S`).

The prompt enforces the JSON envelope contract from §5.7 and documents the scheduler format from §8.

---

## 10. Tool Registry (`tools.json`)

A JSON array of `Tool` objects consumed by both the prompt builder and `src/tools.rs` helpers (`json_orchestrator`, `handle_dynamic_tools`).

Each entry exposes a shell-callable binary the AI may invoke through `dispatch_task`. Bundled tools (see `tools/` directory):

| Name | Tag | Purpose |
|---|---|---|
| `system_stats` | `get_system_info` | CPU / RAM / kernel / uptime. |
| `web_fetcher` | `fetch_web_content` | Scrape readable text from a URL. |
| `email_sender` | `email_dispatch` | Send SMTP email (uses Linux keyring for password injection in `src/tools.rs:109`). |
| `email_account_saver` | `save_email_credentials` | Persist SMTP creds. |
| `notificator` | `send_notification` | Native desktop notification. |
| `curl` | `send_http_request` | Generic HTTP requests, incl. self-trigger. |
| `play_audio` | `play_audio` | Google Cloud TTS playback. |
| `youtube_tiktok_media_downloader` | `youtube_tiktok_media_downloader` | yt-dlp wrapper, search + download modes. |

> The AI invokes tools by emitting a shell `command` (typically `echo '<json>' > /tmp/x.json && <tool> /tmp/x.json`) — **not** by direct JSON tag-matching. The tag-based parsers (`extract_json`, `json_orchestrator`, `handle_dynamic_tools`) in `src/tools.rs` exist as helpers but are not wired into the current `naoko_core_loop`.

---

## 11. Helper Functions (`src/tools.rs`)

| Function | Location | Purpose |
|---|---|---|
| `extract_json(response, tag)` | `src/tools.rs:9` | Pulls content between ` ```tag ` and the next ` ``` `. **Unused** in current engine. |
| `user_confirmed()` | `src/tools.rs:21` | Blocking stdin y/N confirmation. **Unused** in current engine. |
| `handle_tool_logic(response)` | `src/tools.rs:33` | Legacy hard-coded email_dispatch handler. **Unused**. |
| `json_orchestrator(response, tools, qdrant)` | `src/tools.rs:70` | Tag-based router; performs keyring password injection for `email_dispatch`. **Unused**. |
| `handle_dynamic_tools(response, registry)` | `src/tools.rs:137` | Generic tag → executable dispatcher; writes `task.json`. **Unused**. |
| `make_content_clean(content)` | `src/tools.rs:156` | Strips ` ```json ` / ` ``` ` fences from LLM output. **Used** by `engine.rs:283`. |
| `create_linked_chunks(text, doc_id)` | `src/tools.rs:171` | Paragraph chunker producing `LinkedChunk`s with prev/next UUIDs. **Unused**. |

---

## 12. Error Semantics

- **HTTP layer:**
  - `202` → both auth gates passed, task enqueued.
  - `401` → API key missing/wrong.
  - `403` → API key valid but identity not allowlisted.
  - `500` → API key env var not set **or** mpsc channel failure.

- **Engine layer:** Errors that propagate out of `naoko_core_loop` cause the spawned task to exit; the HTTP server keeps running but further triggers will be queued (channel buffer = 100) until full.

- **Provider layer:**
  - Claude / Gemini: non-2xx HTTP response → `Err(format!("... API Error: {}", body))`.
  - ChatGPT: empty `choices[]` → `Err("OpenAI returned no choices")`.
  - Ollama: relies on raw `reqwest` deserialization errors.
  - **Unknown provider name at startup** → `Err(format!("Unknown AI provider in config.json: '{}'", ...))` from `engine.rs:215`.

- **Scheduler layer:** Non-2xx responses are *not* returned as `Err` — they are encoded into the success string starting with `"SYSTEM ERROR: ..."`, allowing the AI to read and react to them inside the ReAct loop.

- **Config layer:**
  - Missing `config.json` → `Err("Failed to read config.json: ...")` from `config.rs:Config::load`.
  - Malformed JSON → `Err("Failed to parse config.json: ...")`.
  - Both cause startup failure before HTTP server binds.

---

## 13. Concurrency Notes

- `mpsc::channel::<TriggerEvent>(100)` — bounded queue of 100; `send().await` will back-pressure on overflow.
- A **single** ReAct loop task processes triggers serially (`while let Some(event) = rx.recv().await` at `engine.rs:245`). Long-running tasks block subsequent triggers.
- Each trigger spends up to `max_react_loops * (network round-trip + poll_retries * poll_interval_secs)` of wall time.

---

## 14. Security Model

### 14.1 Defense in Depth

| Layer | Mechanism | Location | Bypass consequence |
|---|---|---|---|
| HTTP API key | Constant-time header compare via `subtle::ConstantTimeEq` | `api.rs:39-40` | `401 Unauthorized` |
| Identity allowlist | OR-semantics match on `user_id` / `source` / `email` | `api.rs:51`, `config.rs:63-74` | `403 Forbidden` |
| Go scheduler auth | `X-API-Key` header (separate secret) | `jobs.rs:32` | Go scheduler rejects |

### 14.2 Secrets Management

- **API keys** (OpenAI, Gemini, Claude, Scheduler, Naoko) → `.env` (never in `config.json` or source control).
- **SMTP passwords** → Linux keyring (`keyring::Entry`), injected at runtime by `tools.rs:109` (not in config or env).
- **Constant-time comparison** for `NAOKO_API_KEY` prevents timing oracle attacks.

### 14.3 Known Risks

- **Arbitrary command execution:** The AI emits shell commands executed by the Go scheduler. No sandboxing at the Rust layer.
- **No TLS:** HTTP runs cleartext on `0.0.0.0:8080`. API keys are sent in the clear on the network.
- **No rate limiting:** One caller can exhaust the 100-slot mpsc channel.
- **No input validation on `command`:** The AI can emit `rm -rf /` if hallucinating (mitigated only by Go scheduler's execution context).
- **Embedding model hardcoded to Ollama:** Switching the embedding provider requires code changes; mismatched vector sizes cause silent failure or Qdrant errors.

See **[`CONFIG.md`](./CONFIG.md) §9** for additional operational pitfalls.

---

## 15. Migration Notes (Pre-Config → Current)

| Change | Impact | Migration |
|---|---|---|
| `/api/trigger` now requires `X-API-Key` header | **BREAKING** | All callers must add the header. Generate key with `openssl rand -hex 32`, put in `.env` as `NAOKO_API_KEY`. |
| Identity allowlist enforced | **BREAKING** | Add your `user_id` / `source` / `email` to `config.json` allowlists. Empty lists = deny all. |
| `TriggerPayload` gains optional `email` field | Backward-compatible | Existing JSON payloads without `email` still parse (`#[serde(default)]`). |
| Provider/model now configurable | Non-breaking | Old hardcoded `"gemini-3-flash-preview"` behavior preserved if you set that in `config.json`. |
| Service URLs now configurable | Non-breaking | Old hardcoded `localhost` URLs preserved if you set those in `config.json`. |
| ReAct loop limits now configurable | Non-breaking | Old hardcoded `max_loops=10` preserved if you set that in `config.json`. |

---

## 16. Quick Reference

| Layer | Entry Point | File |
|---|---|---|
| HTTP server bootstrap | `main` | `src/main.rs:14` |
| Config loading | `Config::load` | `src/config.rs:56`, called from `main.rs:17` |
| HTTP endpoint | `POST /api/trigger` | `src/api.rs:8` |
| API key check | `handle_trigger` gate 1 | `src/api.rs:17-48` |
| Allowlist check | `handle_trigger` gate 2 | `src/api.rs:51-60`, calls `config.rs:63` |
| Engine task | `naoko_core_loop(rx, config)` | `src/engine.rs:188` |
| Provider dispatch | `ActiveProvider` enum | `src/engine.rs:21-37`, match at `:209-220` |
| Master prompt builder | `generate_master_prompt` | `src/engine.rs:39` |
| Job dispatch | `dispatch_job(…, scheduler_url)` | `src/jobs.rs:5` |
| Job history | `get_job_history(…, scheduler_url)` | `src/jobs.rs:47` |
| Job poll wrapper | `execute_and_poll_job(…, poll_retries, poll_interval)` | `src/engine.rs:127` |
| Memory save / search | `QdrantProvider::{save,search_data}` | `src/providers/qdrant.rs:233`, `:142` |
| Provider trait | `AiProvider` | `src/providers/ai_trait.rs:5` |
| Authorization logic | `Config::is_authorized` | `src/config.rs:63` |

---

## 17. Related Documentation

- **[`CONFIG.md`](./CONFIG.md)** — `config.json` authoring guide (provider selection, allowlist tuning, service URLs, ReAct loop parameters).
- **[`README.md`](./README.md)** — project overview (if exists).
- **Inline rustdoc** — run `cargo doc --open` to browse autogenerated docs from source comments.
