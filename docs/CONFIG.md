# NAOKO-CORE — `config.json` Authoring Guide

> Companion to [`API.md`](./API.md). This file documents how to write and edit `config.json` — the runtime configuration loaded once at startup by `src/main.rs`.

---

## 1. File location and loading

- **Path:** `config.json` at the project root (same directory as `Cargo.toml`).
- **Loaded by:** `src/main.rs:17` via `Config::load("config.json")` (`src/config.rs`).
- **When:** Once, at startup. **Not hot-reloaded** — restart the binary to apply changes.
- **Failure mode:** If the file is missing or malformed, the binary exits before binding the HTTP socket. Error message identifies the problem (parse vs. missing field).
- **Secrets policy:** `config.json` **never** contains secrets. Secrets live in `.env`. The config only stores the *name* of the env var that holds the secret (e.g. `"api_key_env": "NAOKO_API_KEY"`).

---

## 2. Top-level schema

```json
{
  "ai":       { ... },
  "auth":     { ... },
  "services": { ... },
  "engine":   { ... }
}
```

All four sections are **required**. Missing any one → startup fails with a serde error pointing to the missing field.

---

## 3. `ai` — AI provider selection

```json
"ai": {
  "provider": "gemini",
  "model": "gemini-3-flash-preview"
}
```

| Field | Type | Required | Description |
|---|---|---|---|
| `provider` | string | yes | One of `gemini`, `chatgpt` / `openai` / `gpt`, `claude` / `anthropic`, `ollama`. Case-insensitive. Unknown values → startup error from `engine.rs:215`. |
| `model` | string | yes | Provider-specific model name. **No validation** — passed straight to the provider. Wrong values fail at the *first* AI call, not startup. |

### Accepted provider values

| `provider` | Implementation | Endpoint | Auth env var (must exist in `.env`) |
|---|---|---|---|
| `gemini` | `GeminiProvider` | `https://generativelanguage.googleapis.com/v1beta` | `GEMINI_API_KEY` |
| `chatgpt` / `openai` / `gpt` | `ChatGPTProvider` | `https://api.openai.com/v1` | `OPENAI_API_KEY` |
| `claude` / `anthropic` | `ClaudeProvider` | `https://api.anthropic.com/v1` | `CLAUDE_API_KEY` |
| `ollama` | `OllamaProvider` | from `services.ollama_url` | none (local) |

### Common model names

| Provider | Example `model` values |
|---|---|
| Gemini | `gemini-1.5-flash`, `gemini-1.5-pro`, `gemini-2.0-flash-exp` |
| OpenAI | `gpt-4o`, `gpt-4o-mini`, `gpt-4-turbo`, `gpt-3.5-turbo` |
| Claude | `claude-sonnet-4-5-20250929`, `claude-3-5-sonnet-latest`, `claude-3-5-haiku-latest` |
| Ollama | `llama3.1:8b`, `qwen2.5:14b`, anything you've `ollama pull`-ed |

> **Caveat:** the embedding model used by Qdrant memory is **hardcoded to Ollama** (`qwen3-embedding:0.6b`) and is *not* configurable here. Switching `provider` only affects the chat completion call.

### Examples

Switch from Gemini to Claude:
```json
"ai": { "provider": "claude", "model": "claude-3-5-sonnet-latest" }
```

Use a locally-served Ollama model:
```json
"ai": { "provider": "ollama", "model": "llama3.1:8b" }
```

---

## 4. `auth` — API key + identity allowlist

```json
"auth": {
  "api_key_env": "NAOKO_API_KEY",
  "allowed_user_ids": ["SosoTaE"],
  "allowed_sources":  ["cli", "discord", "internal_curl"],
  "allowed_emails":   ["sosotae1615@gmail.com"]
}
```

| Field | Type | Required | Default | Description |
|---|---|---|---|---|
| `api_key_env` | string | yes | — | Name of the env var that holds the shared API key. The key itself goes in `.env`. |
| `allowed_user_ids` | string[] | no | `[]` | Allowlist of `user_id` values from `TriggerPayload`. |
| `allowed_sources` | string[] | no | `[]` | Allowlist of `source` values from `TriggerPayload`. |
| `allowed_emails` | string[] | no | `[]` | Allowlist of `email` values from `TriggerPayload` (optional field; only checked if the caller sent one). |

### How authorization actually works

Two **independent** gates in `src/api.rs` before the request reaches the engine:

1. **API key check** (constant-time compare via the `subtle` crate)
   - Header: `X-API-Key: <value>`
   - Compared against `std::env::var(config.auth.api_key_env)`
   - Mismatch / missing header → `401 Unauthorized`
   - Env var not set on the host → `500 Internal Server Error` (server misconfig)

2. **Identity allowlist** (`Config::is_authorized` in `src/config.rs`)
   - Returns `true` if **any one** of these is true:
     - `payload.user_id ∈ allowed_user_ids`
     - `payload.source ∈ allowed_sources`
     - `payload.email` is `Some(e)` **and** `e ∈ allowed_emails`
   - Otherwise → `403 Forbidden`
   - **Empty lists deny everyone.** This is the "deny by default" behavior.

### Examples

#### Maximum lockdown (single user, single source, single email — all three must be set up correctly):
```json
"auth": {
  "api_key_env": "NAOKO_API_KEY",
  "allowed_user_ids": ["SosoTaE"],
  "allowed_sources":  [],
  "allowed_emails":   []
}
```

#### Dev mode (block everyone except your CLI):
```json
"auth": {
  "api_key_env": "NAOKO_API_KEY",
  "allowed_user_ids": [],
  "allowed_sources":  ["cli"],
  "allowed_emails":   []
}
```

#### Email-only gating (mail bot scenario):
```json
"auth": {
  "api_key_env": "NAOKO_API_KEY",
  "allowed_user_ids": [],
  "allowed_sources":  [],
  "allowed_emails":   ["sosotae1615@gmail.com", "ops@yourdomain.io"]
}
```

#### Effectively disabled identity check (still requires API key):
Add a sentinel `user_id` your callers always send:
```json
"allowed_user_ids": ["any"]
```
Then every payload must set `"user_id": "any"`. There is no `*` wildcard.

### Calling examples

Pass identity by `user_id`:
```bash
curl -X POST http://localhost:8080/api/trigger \
  -H 'X-API-Key: <NAOKO_API_KEY>' \
  -H 'Content-Type: application/json' \
  -d '{"source":"cli","user_id":"SosoTaE","message":"check disk"}'
```

Pass identity by `email`:
```bash
curl -X POST http://localhost:8080/api/trigger \
  -H 'X-API-Key: <NAOKO_API_KEY>' \
  -H 'Content-Type: application/json' \
  -d '{"source":"webhook","user_id":"anon","email":"sosotae1615@gmail.com","message":"..."}'
```

### Generating a strong `NAOKO_API_KEY`

```bash
openssl rand -hex 32
```
Then put the result in `.env`:
```
NAOKO_API_KEY=<paste here>
```

---

## 5. `services` — external service URLs

```json
"services": {
  "ollama_url": "http://localhost:11434",
  "qdrant_url": "http://localhost:6334",
  "qdrant_collection": "naoko_memory",
  "qdrant_vector_size": 1024,
  "scheduler_url": "http://localhost:3000"
}
```

| Field | Type | Required | Description |
|---|---|---|---|
| `ollama_url` | string | yes | Ollama base URL. Used for `qwen3-embedding:0.6b` and for the `ollama` chat provider. Trailing slash optional. |
| `qdrant_url` | string | yes | Qdrant gRPC URL. The default port for Qdrant gRPC is `6334` (HTTP REST is `6333`). |
| `qdrant_collection` | string | yes | Collection name. Auto-created at startup via `check_and_create` if it doesn't exist. |
| `qdrant_vector_size` | u64 | yes | **Must match the embedding dimensionality.** Wrong value → Qdrant upserts fail at runtime. `qwen3-embedding:0.6b` → `1024`. |
| `scheduler_url` | string | yes | Base URL of the Go job scheduler. Trailing slash is stripped automatically (`jobs.rs:15`). |

### Vector-size cheatsheet (must match the embedding model)

| Embedding model | `qdrant_vector_size` |
|---|---|
| `qwen3-embedding:0.6b` (default) | `1024` |
| `nomic-embed-text` | `768` |
| `mxbai-embed-large` | `1024` |
| `text-embedding-3-small` (OpenAI) | `1536` |
| `text-embedding-3-large` (OpenAI) | `3072` |
| `text-embedding-004` (Gemini) | `768` |

> Changing `qdrant_vector_size` after data already exists **will not migrate**. You must delete the collection (or pick a new `qdrant_collection` name) before restart.

### Examples

Run Qdrant + Ollama on a remote host:
```json
"services": {
  "ollama_url": "http://192.168.1.42:11434",
  "qdrant_url": "http://192.168.1.42:6334",
  "qdrant_collection": "naoko_memory",
  "qdrant_vector_size": 1024,
  "scheduler_url": "http://localhost:3000"
}
```

Separate memory per environment:
```json
"qdrant_collection": "naoko_memory_dev"
```

---

## 6. `engine` — ReAct loop tunables

```json
"engine": {
  "max_react_loops": 10,
  "job_poll_retries": 5,
  "job_poll_interval_secs": 2,
  "recent_memory_limit": 100
}
```

| Field | Type | Default in `config.json` | Description |
|---|---|---|---|
| `max_react_loops` | u32 | `10` | Hard cap on inner ReAct iterations per trigger. Prevents the LLM from looping forever when it can't reach `complete`. |
| `job_poll_retries` | u32 | `5` | How many times to poll the Go scheduler for an immediate job's result before giving up. |
| `job_poll_interval_secs` | u64 | `2` | Seconds between scheduler polls. Total wall-clock budget per job = `retries * interval`. |
| `recent_memory_limit` | u32 | `100` | How many recent Qdrant points to inject as `<lastConversation>` context per trigger. |

### Tuning guidance

| Symptom | Try |
|---|---|
| AI gets cut off mid-task | Raise `max_react_loops` (12-15). Higher values risk API spend. |
| Tool output reaches AI as "still running" | Raise `job_poll_retries` or `job_poll_interval_secs` for slow tools. |
| Context window blowing up / slow prompts | Lower `recent_memory_limit` (e.g. 30-50). |
| New memory not being recalled | Raise `recent_memory_limit` or check `score_threshold: 0.3` in `qdrant.rs:151`. |

---

## 7. End-to-end example: minimal valid config

```json
{
  "ai": {
    "provider": "gemini",
    "model": "gemini-1.5-flash"
  },
  "auth": {
    "api_key_env": "NAOKO_API_KEY",
    "allowed_user_ids": ["SosoTaE"],
    "allowed_sources": [],
    "allowed_emails": []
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

Paired `.env`:
```
OPENAI_API_KEY=sk-...
GEMINI_API_KEY=AIza...
CLAUDE_API_KEY=sk-ant-...
JOB_SCHEDULER_API_KEY=...
NAOKO_API_KEY=<openssl rand -hex 32 output>
```

---

## 8. Editing workflow

1. Edit `config.json`.
2. Validate JSON syntax:
   ```bash
   jq . config.json > /dev/null
   ```
3. Restart the binary:
   ```bash
   cargo run --release
   ```
4. Watch startup output for the line `🧠 Active AI provider: <provider> (model: <model>)` — confirms config was applied.

### Quick smoke test

```bash
# Should return 401 (no key)
curl -i -X POST http://localhost:8080/api/trigger \
  -H 'Content-Type: application/json' \
  -d '{"source":"cli","user_id":"SosoTaE","message":"hi"}'

# Should return 403 (key OK but user_id not allowlisted)
curl -i -X POST http://localhost:8080/api/trigger \
  -H 'X-API-Key: <NAOKO_API_KEY>' \
  -H 'Content-Type: application/json' \
  -d '{"source":"nope","user_id":"hacker","message":"hi"}'

# Should return 202
curl -i -X POST http://localhost:8080/api/trigger \
  -H 'X-API-Key: <NAOKO_API_KEY>' \
  -H 'Content-Type: application/json' \
  -d '{"source":"cli","user_id":"SosoTaE","message":"hi"}'
```

---

## 9. Common pitfalls

| Mistake | Symptom | Fix |
|---|---|---|
| Putting secrets directly in `config.json` | Secrets risk being committed to git | Keep `api_key_env` pointing to a `.env` var. |
| `qdrant_vector_size` mismatched with embedding model | Qdrant `upsert` errors at runtime | Use the cheatsheet in §5. Recreate the collection if changed. |
| `provider: "claude"` with a Gemini model string | Runs fine, fails at first chat call | Match `model` to `provider`. |
| Empty allowlists with `NAOKO_API_KEY` set | Every authenticated call gets `403` | Add at least one entry to one of the three lists. |
| Bare `localhost` when Qdrant runs in Docker | Connection refused | Use `host.docker.internal` or the container's hostname. |
| Forgetting to restart after edits | "Config changes have no effect" | Config is load-once; restart the process. |
| Trailing comma in JSON | `Failed to parse config.json` at startup | JSON spec forbids trailing commas. Run `jq . config.json`. |
| `NAOKO_API_KEY` unset on host | All requests `500` | Add it to `.env` or set it in the systemd unit. |

---

## 10. What you cannot configure here

Out-of-scope for `config.json`; documented for completeness:

- **HTTP bind address** — hardcoded to `0.0.0.0:8080` in `src/main.rs:36`.
- **Embedding provider / model** — hardcoded to Ollama `qwen3-embedding:0.6b`.
- **Qdrant similarity** — hardcoded cosine in `src/providers/qdrant.rs`.
- **Qdrant `score_threshold`** — hardcoded `0.3` at `src/providers/qdrant.rs:151`.
- **Master prompt template** — string literal in `generate_master_prompt` (`src/engine.rs:39`).
- **Tools registry** — separate file: `tools.json`.
- **TLS, rate limiting, hot reload** — not implemented.

If you need any of these to be runtime-configurable, they have to be lifted into `Config` first (and corresponding code paths refactored to read from it).
