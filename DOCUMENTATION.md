# NAOKO-CORE — Complete Technical Documentation

**Version:** 0.1.0
**Language:** Rust (edition 2024)
**Binary/Lib name:** `NAOKO_AI`
**Author:** Ioseb (Soso) Tavdgiridze — Batumi Shota Rustaveli State University, Computer Science
**Purpose:** Autonomous, multi-platform AI agent framework with associative long-term memory, tool execution, and self-supervising reasoning loops.

---

## Table of Contents

1. [System Overview](#1-system-overview)
2. [High-Level Architecture](#2-high-level-architecture)
3. [Entry Point & HTTP API](#3-entry-point--http-api)
4. [Security & Authentication Algorithms](#4-security--authentication-algorithms)
5. [Configuration System](#5-configuration-system)
6. [The Core Engine — ReAct Loop Algorithm](#6-the-core-engine--react-loop-algorithm)
7. [Memory System — Agent Memory Client](#7-memory-system--agent-memory-client)
8. [Proactive Question Generation Algorithm](#8-proactive-question-generation-algorithm)
9. [Loop Detection Algorithms](#9-loop-detection-algorithms)
10. [AI Loop Supervisor Algorithm](#10-ai-loop-supervisor-algorithm)
11. [JSON Repair Algorithm](#11-json-repair-algorithm)
12. [Session Management](#12-session-management)
13. [Session Persistence (SQLite + FTS5)](#13-session-persistence-sqlite--fts5)
14. [Job Scheduler Integration](#14-job-scheduler-integration)
15. [AI-Driven Response Delivery](#15-ai-driven-response-delivery)
16. [AI Provider Layer](#16-ai-provider-layer)
17. [Task Planner (Dormant Feature)](#17-task-planner-dormant-feature)
18. [Tool Ecosystem](#18-tool-ecosystem)
19. [Model Routing & Cost Optimization](#19-model-routing--cost-optimization)
20. [Data Stores Summary](#20-data-stores-summary)
21. [Complete Request Lifecycle — Worked Example](#21-complete-request-lifecycle--worked-example)
22. [Building, Running & Testing](#22-building-running--testing)
23. [Project Layout](#23-project-layout)

---

## 1. System Overview

NAOKO-CORE is an **autonomous agentic AI system**. It receives natural-language requests from multiple platforms (Telegram, CLI, internal HTTP, desktop, voice), reasons about them using large language models, retrieves relevant long-term memories from an external associative memory service, executes shell-level tools through a job scheduler, and delivers the response back to the originating platform.

The design centers on five ideas:

1. **ReAct cognition** — the AI operates in an explicit *Reason → Act → Observe* loop rather than single-shot answering.
2. **Associative memory** — all long-term knowledge lives in an external `agent_memory` service that models memories as a graph (vector similarity + explicit connections + usage frequency), isolated per user.
3. **Everything is a shell command** — tools are ordinary executables; the AI composes commands, and a separate Go-based job scheduler runs them and reports results.
4. **Defense in depth against runaway loops** — three independent mechanisms (deterministic status handling, rule-based loop detection, and a second cheap AI "supervisor") prevent the agent from repeating work.
5. **Fault tolerance over strictness** — malformed AI output is repaired (JSON fixer), invalid schedules degrade to immediate execution, supervisor failures fail open.

### External services NAOKO depends on

| Service | Default URL | Role |
|---|---|---|
| **agent_memory** | `http://localhost:8081` | Long-term associative memory (per-user, graph-based) |
| **Job scheduler** (Go) | `http://localhost:3000` | Executes/schedules shell commands, stores execution history |
| **Anthropic API** | `api.anthropic.com` | Main reasoning model (Claude) |
| **Ollama** (optional) | `http://localhost:11434` | Local models + embeddings |
| **NAOKO itself** | `http://0.0.0.0:8080` | Public trigger endpoint |

---

## 2. High-Level Architecture

```
                            ┌──────────────────────────────────────────────┐
                            │                 NAOKO-CORE                   │
                            │                                              │
 Telegram ─┐                │  ┌────────────┐    mpsc     ┌─────────────┐  │
 CLI ──────┤  POST          │  │ Actix-Web  │  channel    │   Engine    │  │
 Desktop ──┼─ /api/trigger ─┼─▶│  API layer │────────────▶│ (ReAct loop)│  │
 Voice ────┤  X-API-Key     │  │  api.rs    │  (cap 100)  │  engine.rs  │  │
 curl ─────┘                │  └────────────┘             └──────┬──────┘  │
                            │        │ auth: constant-time       │         │
                            │        │ key + identity allowlist  │         │
                            │                                    │         │
                            │   ┌────────────────┬───────────────┼──────┐  │
                            │   ▼                ▼               ▼      ▼  │
                            │ Question       Loop Detector   JSON     AI  │
                            │ Generator      + Supervisor    Fixer  Provider
                            │ (haiku)        (rules + haiku)        (sonnet)
                            └───────┬────────────────┬───────────────┬────┘
                                    │                │               │
                          ┌─────────▼──────┐  ┌──────▼───────┐  ┌────▼─────────┐
                          │  agent_memory  │  │Job Scheduler │  │ Anthropic /  │
                          │  (per-user     │  │ (Go, :3000)  │  │ OpenAI /     │
                          │  graph memory) │  │ exec + cron  │  │ Gemini /     │
                          │  :8081         │  └──────┬───────┘  │ Ollama       │
                          └────────────────┘         │          └──────────────┘
                                                     ▼
                                          tools/: telegram_sender,
                                          email_sender, notificator,
                                          play_audio, web_fetcher, ...
```

### Threading model

- `main()` runs under `#[actix_web::main]` (Tokio runtime).
- One **HTTP server** (Actix) with any number of worker threads accepts triggers.
- One **engine task** (`tokio::spawn`) consumes the `mpsc::channel::<TriggerEvent>(100)` queue serially — events are processed one at a time, in arrival order. The channel gives natural back-pressure at 100 queued events.
- One optional **background maintenance task** (spawned by the engine) runs memory reflection/deduplication on an interval timer.
- Session state is shared behind `Arc<Mutex<HashMap>>`; config behind `Arc<Config>`.

---

## 3. Entry Point & HTTP API

### 3.1 `main.rs` — Startup sequence

```
1. dotenv::dotenv()               → load .env (API keys)
2. Config::load("config.json")    → parse config into Arc<Config>; fail fast on error
3. mpsc::channel(TriggerEvent,100)→ create the API→engine queue
4. tokio::spawn(naoko_core_loop)  → start the engine consumer
5. HttpServer::bind(0.0.0.0:8080) → start Actix with the /api/trigger service
```

Required environment variables (`.env`):

| Variable | Used by |
|---|---|
| `ANTHROPIC_API_KEY` | ClaudeProvider (main model) |
| `OPENAI_API_KEY` | ChatGPTProvider (if provider = chatgpt) |
| `GEMINI_API_KEY` | GeminiProvider (if provider = gemini) |
| `NAOKO_API_KEY` | Inbound auth for `/api/trigger` (name configurable via `auth.api_key_env`) |
| `JOB_SCHEDULER_API_KEY` | Outbound auth to the job scheduler (name configurable via `services.scheduler_api_key_env`) |

### 3.2 `POST /api/trigger` (api.rs)

Request:

```json
{
  "source":  "telegram",          // originating platform
  "user_id": "SosoTaE1",          // identity; also the memory namespace
  "message": "what do you know about me",
  "email":   "optional@mail.com"  // optional, used by email allowlist
}
```

Responses:

| Code | Meaning |
|---|---|
| `202 Accepted` | Event queued to engine (processing is asynchronous) |
| `401 Unauthorized` | Bad/missing `X-API-Key` |
| `403 Forbidden` | Identity not in any allowlist |
| `500` | Server misconfigured (key env var unset) or queue send failed |

The endpoint is **fire-and-forget**: it returns as soon as the event enters the queue. The answer reaches the user later through the platform sender tool (e.g. `telegram_sender`), not through this HTTP response.

---

## 4. Security & Authentication Algorithms

### 4.1 Constant-time API key comparison

To prevent **timing attacks** (measuring response latency to guess the key byte by byte), the key check uses the `subtle` crate:

```rust
let key_ok = provided.len() == expected_key.len()
    && bool::from(provided.as_bytes().ct_eq(expected_key.as_bytes()));
```

Algorithm:
1. Compare lengths first (differing lengths deny immediately — length is not secret).
2. `ct_eq` XORs every byte pair and ORs the results, always touching all bytes, so execution time is independent of *where* the first mismatch occurs.

### 4.2 Identity allowlist (OR-semantics)

`Config::is_authorized(source, user_id, email)`:

```
authorized ⇔ user_id ∈ allowed_user_ids
           ∨ source  ∈ allowed_sources
           ∨ email   ∈ allowed_emails
```

Any single match grants access; **all-empty lists deny everyone** (secure default). This lets you, e.g., allow the whole `telegram` source while also whitelisting one specific `user_id` from other sources.

---

## 5. Configuration System

`config.rs` deserializes `config.json` into four sections. Every optional field has a `#[serde(default = ...)]` function, so a minimal config still works.

### 5.1 `ai` — model selection

| Field | Current value | Purpose |
|---|---|---|
| `provider` | `claude` | One of `gemini` / `chatgpt` / `claude` / `ollama` |
| `model` | `claude-sonnet-5` | Main ReAct reasoning model |
| `classification_model` | `claude-haiku-4-5` | Cheap model: question generation, loop supervisor |
| `summarization_model` | `claude-haiku-4-5` | Reserved for summarization features |
| `planning_model` | `claude-sonnet-4-5` | Reserved for the (dormant) planner |

Fallback accessors `get_classification_model()` / `get_summarization_model()` / `get_planning_model()` return the main `model` when the specific one is unset.

### 5.2 `auth`

| Field | Purpose |
|---|---|
| `api_key_env` | **Name** of the env var holding the inbound API key (indirection keeps secrets out of config.json) |
| `allowed_user_ids` / `allowed_sources` / `allowed_emails` | OR-semantics allowlists (§4.2) |

### 5.3 `services`

| Field | Default | Purpose |
|---|---|---|
| `ollama_url` | — | Ollama endpoint (chat + embeddings) |
| `scheduler_url` | — | Job scheduler base URL |
| `scheduler_api_key_env` | `JOB_SCHEDULER_API_KEY` | Env var name for scheduler auth |

### 5.4 `engine`

| Field | Default | Meaning |
|---|---|---|
| `max_react_loops` | — (config: 5) | Hard cap on ReAct iterations per request |
| `job_poll_retries` | — (config: 5) | Max polls while waiting for a job |
| `job_poll_interval_secs` | — (config: 2) | Seconds between job polls |
| `session_ttl_minutes` | 30 | Idle time before a session expires |
| `max_session_messages` | 50 (config: 30) | Context-window trim limit |
| `recent_memory_limit`, `semantic_*`, `enable_deduplication`, `deduplication_*`, `enable_summarization`, `summarization_*`, `enable_hybrid_search`, `keyword_boost`, `enable_planning`, `planning_complexity_threshold` | various | Legacy knobs from the Qdrant era / dormant planner; parsed but not used by the current engine |

### 5.5 `agent_memory`

| Field | Default | Meaning |
|---|---|---|
| `enabled` | true | Master switch |
| `api_url` | `http://localhost:8081` | agent_memory endpoint |
| `association_depth` | 2 | Graph hops during retrieval (§7.3) |
| `reflection_enabled` | true | Enables the background maintenance task |
| `reflection_threshold` | 0.7 | Cosine-similarity threshold for auto-linking |
| `dedup_enabled` / `dedup_threshold` | true / 0.92 | Semantic duplicate merging |
| `maintenance_interval_hours` | 1 | Background task period |
| `use_ai_reflection` | false (config: true) | Additionally run LLM-guided linking |

---

## 6. The Core Engine — ReAct Loop Algorithm

`engine.rs :: naoko_core_loop(rx, config)` is the heart of the system. Below is the complete algorithm.

### 6.0 One-time initialization

```
1. Select ActiveProvider from config.ai.provider:
     gemini  → GeminiProvider::new(GEMINI_API_KEY)
     chatgpt → ChatGPTProvider::new(OPENAI_API_KEY)
     claude  → ClaudeProvider::new(ANTHROPIC_API_KEY)
     ollama  → OllamaProvider::new(Client, services.ollama_url)
   (ActiveProvider is an enum that statically dispatches the AiProvider trait —
    avoids Box<dyn> while keeping one uniform call site.)

2. Create AgentMemoryClient(api_url, "default") and health-check it
   (GET on the base URL; abort startup if unreachable).

3. Load tools.json → Vec<Tool>  (name, executable, tag, description).

4. Create in-memory SessionManager and open SQLite SessionDatabase
   ("naoko_sessions.db"; non-fatal if it fails).

5. If agent_memory.reflection_enabled:
     spawn background maintenance task (§7.5).
```

### 6.1 The system ("master") prompt

`generate_master_prompt(tools, origin_channel)` renders a template that tells the model:

- **Identity**: "You are NAOKO-CORE… strict Search, Evaluate, Act cognitive loop."
- **Response delivery** (AI-driven, no hardcoded routing): the prompt names the
  origin platform and makes the model itself responsible for delivery — scan
  the tool list for a sender that reaches that platform, recall addressing
  details (chat IDs, emails) from memory, send via `tool_call`; only if no tool
  can reach the platform does `user_message` alone suffice.
- **Response format** — the model must answer with *only* this JSON object:

```json
{
  "user_message":   "conversational reply (ALWAYS required)",
  "context_queries": ["questions for memory search"],
  "tool_call": {
    "name": "dispatch_task",
    "args": { "command": "shell command", "schedule": null }
  },
  "status": "complete | needs_context | waiting_for_user"
}
```

- `schedule` must be JSON `null` for immediate execution or an object like `{"times":["daily"]}` for cron scheduling (string `"null"` is explicitly forbidden — see §6.7).
- **Available commands** — the rendered list of every tool from tools.json with its usage description.
- **Critical rules** — never repeat a command; tool results come back as `<tool_result>`; *"a successful sender tool call IS your delivered response — never send it again."*

### 6.2 Per-event pipeline (main loop)

For every `TriggerEvent` popped from the channel:

```
┌────────────────────────────────────────────────────────────────────┐
│ STEP 1  Create per-user memory client                              │
│         AgentMemoryClient::new(api_url, event.user_id)             │
│         → every memory op carries X-User-Id: <user_id>,            │
│           giving complete multi-tenant isolation.                  │
│                                                                    │
│ STEP 2  Session bookkeeping                                        │
│         every 10th event: SessionManager::prune_expired(TTL)       │
│         session_id = "source:user_id"                              │
│         get_or_create(session_id); insert/refresh system prompt    │
│         messages = session.get_messages(max_session_messages)      │
│           (trim algorithm keeps [0] = system + newest N-1, §12.2)  │
│                                                                    │
│ STEP 3  PROACTIVE QUESTION GENERATION (§8)                         │
│         haiku call → list of "missing info" questions              │
│         → auto-search agent_memory for answers                     │
│         → inject <pre_searched_facts> / <unanswered_questions>     │
│                                                                    │
│ STEP 4  MEMORY SEARCH                                              │
│         memories = user_memory.query(event.message,                │
│                                      association_depth, ..)        │
│         → format as <conversations> XML block (§7.4)               │
│         → push as user message                                     │
│                                                                    │
│ STEP 5  push "PLATFORM: {source}\nREQUEST: {message}"              │
│                                                                    │
│ STEP 6  REACT LOOP (up to max_react_loops iterations) — §6.3       │
└────────────────────────────────────────────────────────────────────┘
```

### 6.3 One ReAct iteration

```
loop (react_iteration = 1 .. max_react_loops):

  a) EVALUATE
     ai_result = provider.send_chat(ChatRequest{model, messages, stream:false})
     ai_text   = ai_result.message.content.trim()

  b) PARSE (fault-tolerant)
     value = JsonFixer::fix_and_parse(ai_text)          (§11)
     if parse ok AND validate_ai_response(value):
         response: AiResponse = from_value(value)
     else:
         response = AiResponse{ user_message: full text,
                                status: "complete", no tool, no queries }
         (graceful degradation: unparseable output becomes a plain reply)

  c) record assistant message into session

  d) CONTEXT QUERIES (reactive memory retrieval)
     if response.context_queries non-empty AND status == "needs_context":
         for each query: user_memory.query(...) →
             push "<context_result>…</context_result>" as user message
         continue                     → model re-evaluates with new facts

  e) TOOL EXECUTION (if response.tool_call present)          → §6.4–6.8

  f) STORE CONVERSATION (§7.2)
     user_memory.store(["user: {message}", "bot: {user_message}"])
     (co-occurring batch → the two memories are auto-linked in the graph)

  g) PERSIST session snapshot to SQLite (§13), update SessionManager
     (delivery already happened in step e — the sender tool IS the response)

  h) TERMINATION CHECK
     status == "complete"        → break  (task done)
     status == "waiting_for_user"→ break  (blocked on human)
     else                        → next iteration
```

### 6.4 Tool-call handling (inside step e)

```
extract command = tool_call.args.command (string)

1. RULE-BASED LOOP CHECK (§9)
   if loop_detector.check_loop(command, status) → Some(reason):
       push "<error>⚠️ LOOP DETECTED: {reason} … try a completely
             different approach</error>"
       continue          (no execution; model must re-plan)

2. AI SUPERVISOR CHECK (§10) — only from the 2nd command onward
   verdict = check_progress(provider, classification_model,
                            user_request, executed_commands, command)
   verdict.stop  → break out of the ReAct loop entirely
   verdict.error → fail open (log and proceed)

3. record command + status into loop_detector; session.mark_task_completed
```

### 6.5 Schedule extraction & validation

LLMs frequently emit `"schedule": ""`, `"schedule": "null"`, or a bare string
instead of JSON `null`/object. The Go scheduler hard-rejects anything that is
not a valid `Schedule` object. The engine therefore normalizes:

```
match args.schedule:
  Null                          → None   (immediate execution)
  Object(_)                     → Some(schedule)  (cron job)
  String(s) if s=="" or "null"  → None
  anything else                 → warn + None     (graceful degradation)
```

`is_immediate = schedule.is_none()` decides the endpoint (§14).

### 6.6 Job dispatch & result polling

```
job_result = dispatch_job(command, schedule, scheduler_key, scheduler_url)
             → returns job ID string (parsed out of the JSON response)

if is_immediate:
    if job_result parses as u32 job_id:
        sleep(poll_interval)
        loop (attempt = 1 .. job_poll_retries):
            stdout = get_job_history(job_id)     // "STATUS: …\nOUTPUT:\n…"
            "STATUS: succeeded" → job_succeeded=true;  push <tool_result>; break
            "STATUS: failed"    → job_succeeded=false; push <tool_result>; break
            "STATUS: pending"   → keep polling
            unknown             → treat as complete; push <tool_result>; break
            attempts exhausted  → push "<tool_result>Job N is still running</tool_result>"; break
    else:                        // scheduler returned direct output
        job_succeeded = true; push <tool_result>{raw}</tool_result>
else:                            // cron job created, don't wait
    job_succeeded = true; push "<tool_result>Scheduled job created</tool_result>"
```

Maximum wait for an immediate job: `job_poll_retries × job_poll_interval_secs`
(default 5 × 2 s = 10 s).

### 6.7 The duplicate-send fix (status-aware continuation)

Historically the engine looped back to the model after *every* tool result,
which caused the model to re-send Telegram messages it had already sent. The
current rule:

```
if response.status == "complete" AND job_succeeded:
    → FALL THROUGH to storage/dispatch/persist, then break.
      (The successful sender call WAS the response delivery;
       a further AI pass could only repeat it.)
else:
    → continue (the model must see the failure / still-running result,
       or it explicitly declared more steps)
```

Together with the loop detector, the supervisor, and the prompt rule
("a successful send is final"), this gives four independent layers against
duplicate actions.

---

## 7. Memory System — Agent Memory Client

`providers/agent_memory_client.rs` is an HTTP client for the external
**agent_memory** service — a file-system-backed associative memory with vector
search, an explicit connection graph, frequency tracking, and autonomous
reflection.

### 7.1 Multi-tenancy

Every request carries the header `X-User-Id: <user>`. The engine creates a
fresh client per event with `event.user_id`, so **each user has a fully
isolated memory space**; the background maintenance client uses `"default"`.

### 7.2 Store — co-occurrence linking

```
POST /api/store    body: {"texts": ["user: …", "bot: …"]}
response:          {"stored": ["id1","id2"]}
```

Texts stored in one batch are treated as **co-occurring** — agent_memory links
them together in the graph. The engine always stores the user turn and the bot
turn as one batch, so every exchange becomes a connected pair of nodes.

### 7.3 Query — associative retrieval algorithm

```
GET /api/query?q=<urlencoded>&association_depth=D [&source=…]
response: { "query": "...", "matches": [MemoryNode…] }
```

The server-side algorithm (as observed through the API):

1. **Vector phase** — embed the query, return the top nodes by cosine
   similarity (`score > 0`, `via_association: false`).
2. **Graph expansion phase** — from each seed node, follow explicit
   connections up to `association_depth` hops; collected nodes arrive with
   `score: 0.0`, `via_association: true`.

This is why a query like *"hello"* returns not only greeting memories but also
the user's name, profession, and university — those facts are graph-connected
to earlier conversations. `association_depth` is the recall/precision dial:
`0` = pure vector search, `2` (current setting) = friends-of-friends.

`MemoryNode` (client-side, serde-hardened against API variations):

```rust
pub struct MemoryNode {
    pub id: String,
    pub text: String,
    pub source: Option<String>,          // null-tolerant
    #[serde(alias="similarity", alias="score")]
    pub score: f32,
    pub frequency: usize,                // times recalled/reinforced
    pub connections: usize,              // graph degree
    pub created_at: Option<String>,
    pub via_association: Option<bool>,
}
```

### 7.4 Context formatting

`format_memories_as_history` renders retrieved nodes as pseudo-XML the model
can read natively:

```xml
<conversations>
<user timestamp="…" score="0.43" frequency="2">user: გამარჯობა</user>
<naoko timestamp="…" score="0.31" frequency="1">ვარ ბექენდ დეველოპერი…</naoko>
</conversations>
```

`source == "user"` maps to `<user>`, everything else to `<naoko>`. Score and
frequency are exposed so the model can weigh reliability.

### 7.5 Background maintenance task

Spawned once at startup if `reflection_enabled`:

```
every maintenance_interval_hours:
    1. POST /api/reflect     {"threshold": reflection_threshold}
       → autonomously links memory pairs with similarity ≥ threshold
         (no LLM; returns {"created": N, "links": [...]})
    2. if use_ai_reflection:
       POST /api/reflect_ai  {"threshold": t, "limit": 50}
       → an LLM inspects candidate pairs and decides which to link
    3. POST /api/dedup       {"threshold": dedup_threshold, "use_ai": false}
       → merges near-duplicate memories (≥0.92 similarity), summing
         their frequency and union-ing their connections
         (returns {"merged": N, "merges": [...]})
```

This mimics human memory consolidation: frequent, similar experiences merge;
related experiences grow associations.

### 7.6 Other client operations

| Method | Endpoint | Use |
|---|---|---|
| `list(user)` | `GET /api/list` | Dump all memories for a user |
| `connect(a,b,reason)` | `POST /api/connect` | Manual graph edge |
| `export` / `import` | `GET/POST /api/export|import` | Backup / migration |
| `health()` | `GET /` | Startup liveness probe (service has no `/health`) |

---

## 8. Proactive Question Generation Algorithm

`question_generator.rs` — runs **before** the main model sees the request, on
the cheap `classification_model`.

### 8.1 Phase 1 — generate questions

`generate_questions(user_request, task_description, available_context, llm, model)`
prompts Haiku with a rigid instruction set (ask only what is absolutely
necessary, max 5, include search keywords, mark `required`) and few-shot
examples, expecting:

```json
{
  "questions": [
    { "question_text": "What is John's Telegram username or chat ID?",
      "context": "needed to identify the recipient",
      "search_keywords": ["John","Telegram","chat_id","contact"],
      "required": true, "default_value": null }
  ],
  "reasoning": "…"
}
```

Parsing is tolerant: the code slices from the first `{` to the last `}` before
`serde_json::from_str`, so surrounding prose doesn't break it.

### 8.2 Phase 2 — answer questions from memory

`search_answers_in_memory(questions, memory_client, association_depth)`:

```
for each question:
    for each keyword in question.search_keywords:      // first-hit wins
        memories = agent_memory.query(keyword, depth)
        joined   = memories.map(.text).join("\n")
        if joined.len() > 20:                          // "meaningful" filter
            answer = joined; break
    answers.push((index, answer_or_none))
```

### 8.3 Phase 3 — partition & inject

`filter_unanswered_questions` splits into `(unanswered, answered)`; the engine
injects both into the model's context:

```xml
<pre_searched_facts>
Q: What is John's Telegram ID?
A: user: John's Telegram ID is 123456 …
</pre_searched_facts>

<unanswered_questions>
- What message should be sent? (needed for composition)
Note: Use context_queries to ask user for this information
</unanswered_questions>
```

**Effect:** for requests whose prerequisites already live in memory, the main
model can act in a single ReAct iteration instead of spending loops on
`needs_context` round-trips — trading one cheap Haiku call for one or more
expensive Sonnet calls.

`store_answers_in_memory` (available, used by CLI-era flows) writes
user-provided answers back as `"Q: …\nA: …\nContext: …"` facts so the same
question never needs asking twice.

---

## 9. Loop Detection Algorithms

`loop_detector.rs` — a rule-based detector consulted before *every* tool
execution. It keeps two ring buffers (`VecDeque`, capacity 10): executed
commands (with timestamps) and AI statuses.

`check_loop(command, status)` runs five detectors in order; the first hit
returns `Some(reason)` and blocks execution:

### 9.1 Exact duplicate

```
∃ record ∈ history : record.command == command  → LOOP
```

### 9.2 Pattern repetition

Detects repeating cycles in the recent history:

- **Length-2 cycle** — last four commands `[…, a, b, a, b]` where
  `h[-1]==h[-3] ∧ h[-2]==h[-4]` → "Oscillating pattern".
- **Length-3 cycle** — last six commands `[a,b,c,a,b,c]` where
  `h[-1]==h[-4] ∧ h[-2]==h[-5] ∧ h[-3]==h[-6]` → "Repeating 3-command pattern".

### 9.3 Oscillation (A→B→A)

Last three commands satisfy `h[-1]==h[-3] ∧ h[-1]!=h[-2]` → the agent is
bouncing between two actions.

### 9.4 Fuzzy similarity (token Jaccard-style)

Compared against the last 3 commands:

```
similarity(s1,s2) = |tokens(s1) ∩ tokens(s2)| / max(|tokens(s1)|, |tokens(s2)|)
LOOP if similarity > 0.85
```

Tokens are whitespace-split words. This catches "same command, slightly
different message text" — e.g. two `telegram_sender` calls to the same user
with reworded content — which exact matching misses. (Its blind spot — heavy
rewording pushes similarity below 0.85 — is exactly what the AI supervisor in
§10 covers.)

### 9.5 Status loop

Last three recorded statuses identical **and** current status ≠ `complete`
→ the agent is stuck in e.g. `needs_context` without progressing.

### 9.6 On detection

The engine does **not** execute the command. It injects:

```xml
<error>⚠️ LOOP DETECTED: {reason}
You are repeating actions without making progress.
Please try a completely different approach or ask the user for guidance.</error>
```

plus a diagnostic summary of recent commands, then `continue`s so the model
re-plans. Helpers `recent_commands()` / `command_count()` feed the supervisor.

---

## 10. AI Loop Supervisor Algorithm

`loop_supervisor.rs` — a **second, cheap model acting as a watchdog** over the
main model. Rules catch syntactic repetition; the supervisor catches *semantic*
repetition ("the answer was already delivered, just in different words").

### Trigger condition

Runs only when `loop_detector.command_count() >= 1` — i.e. the first command of
a request is always free (zero added cost/latency for simple one-tool tasks).

### Algorithm

```
prompt(haiku):
    USER REQUEST: {original message}
    COMMANDS ALREADY EXECUTED SUCCESSFULLY (in order): 1. … 2. …
    THE AGENT NOW WANTS TO EXECUTE: {proposed command}
    Signs of a loop: same effect with different wording;
    request already fulfilled; nothing new toward the goal.
    Respond ONLY: {"action": "continue"|"stop", "reason": "one sentence"}

verdict = JsonFixer::fix_and_parse(response) → SupervisorVerdict
```

### Decision handling (in engine)

| Outcome | Action |
|---|---|
| `action == "stop"` | `break` — the entire ReAct loop ends immediately ("stop signal") |
| `action == "continue"` | proceed to execute, log the reason |
| any error (network, JSON, model) | **fail open** — execute anyway; a watchdog outage must never block real work |

Cost: one Haiku call (few hundred tokens) per command from the second command
onward — far cheaper than the duplicate Sonnet iterations it prevents.

---

## 11. JSON Repair Algorithm

`json_fixer.rs::JsonFixer::fix_and_parse(text)` — LLMs sometimes emit broken
JSON (trailing commas, missing commas, unbalanced braces, prose around the
object, control characters from multilingual text). The fixer runs four
escalating stages, returning at the first stage that yields valid JSON:

### Stage 1 — parse as-is
Plain `serde_json::from_str`. (Fast path; costs microseconds.)

### Stage 2 — extraction
`extract_json_object`: slice from the **first `{`** to the **last `}`**.
Strips markdown fences and any narration before/after the object.

### Stage 3 — common fixes (`apply_common_fixes`)

| Fix | Transformation |
|---|---|
| Trailing commas | `",}"→"}"`, `",]"→"]"` |
| Missing comma between fields | regex `("\s*)\n(\s*"[^"]+":)` → insert `,` |
| Single-quoted keys | regex `'([^']+)':` → `"$1":` |
| Control characters | filter out all `char::is_control` except `\n`, `\t` |

### Stage 4 — aggressive fixes (`apply_aggressive_fixes`)

1. **Brace balancing** — append `}` × (count(`{`) − count(`}`)); same for `]`.
2. **Unclosed string healing** — if the quote count is odd, insert a closing
   `"` before the next structural character (`,`/`}`/`]`) after the last
   quote, or append at the end.

### Validation

`validate_ai_response(value)` — even syntactically valid JSON is only accepted
as an AiResponse if it is an object containing at least one of
`user_message` / `tool_call` / `context_queries`. Anything else (and any text
that survives no stage) is wrapped as a plain
`AiResponse{user_message: raw_text, status:"complete"}` — the system never
crashes on model output.

---

## 12. Session Management

`session.rs` — short-term (in-RAM) conversation state.

### 12.1 Data model

```
Session { messages: Vec<Message>, last_activity, created_at,
          completed_tasks: Vec<String> }
SessionManager { sessions: Arc<Mutex<HashMap<String, Session>>> }
session_id = "{source}:{user_id}"          // e.g. "telegram:SosoTaE1"
```

One session per (platform, user) pair — the same user on Telegram and CLI has
two independent conversations.

### 12.2 Context-window trimming algorithm

`get_messages(max)` — keep the system prompt and the freshest history:

```
if len ≤ max: return all
else:        return [ messages[0] ]                       // system prompt
                    + messages[len-(max-1) .. len]        // newest max-1
```

The middle of a long conversation is dropped (its durable content lives in
agent_memory anyway).

### 12.3 TTL expiry

`is_expired(ttl)` ⇔ `now − last_activity > ttl_minutes`. The engine calls
`prune_expired` on every 10th event (amortized cleanup, no timer thread).
`touch()` refreshes on every appended message.

### 12.4 Completed-task ledger

`mark_task_completed(command)` / `is_task_completed(command)` — a per-session
record of executed commands, persisting across requests within the TTL (the
loop detector by contrast resets per request).

---

## 13. Session Persistence (SQLite + FTS5)

`session_db.rs` — durable audit log in `naoko_sessions.db`.

### Schema

```sql
CREATE TABLE sessions (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  session_id TEXT NOT NULL UNIQUE,   -- "source:user_id"
  user_id TEXT, source TEXT,
  user_input TEXT,                   -- original request
  chain_of_thought TEXT,             -- raw AI JSON (reasoning trace)
  ai_output TEXT,                    -- final user_message
  summary TEXT, status TEXT,
  created_at TEXT,                   -- RFC3339
  message_count INTEGER, tokens_used INTEGER
);
CREATE INDEX idx_user_id / idx_source / idx_created_at (DESC);
CREATE VIRTUAL TABLE sessions_fts USING fts5(session_id UNINDEXED, summary);
```

### Algorithms

- **Upsert** — `INSERT … ON CONFLICT(session_id) DO UPDATE` keeps one row per
  session, updated after every ReAct pass.
- **FTS sync** — FTS5 lacks UPSERT, so the code does delete-then-insert of the
  summary row on every save.
- **Full-text search** — `search_by_summary(query)` joins `sessions_fts MATCH
  ?` back to the main table, ordered by recency.
- **Retention** — `cleanup_old_sessions(days)` deletes by `created_at` cutoff,
  then garbage-collects orphaned FTS rows with a `NOT IN` subquery.
- Accessors: `get_user_sessions`, `get_source_sessions`, `get_session`,
  `get_stats` (total / completed / total messages).

Concurrency: a single `Connection` behind `Arc<Mutex>` — serialized writes,
sufficient for the engine's single-consumer design.

---

## 14. Job Scheduler Integration

`jobs.rs` — client for the external Go scheduler. NAOKO never executes shell
commands itself; **all** execution is delegated.

### 14.1 Endpoint selection

```
schedule == None  → POST {scheduler}/api/execute       (run now)
schedule == Some  → POST {scheduler}/api/create/job    (cron)
```

Payload (`JobPayload`): `{ "name": "AI Task - HH:MM:SS", "command": "...",
"schedule": {...}? }` — `schedule` is omitted entirely when `None`
(`skip_serializing_if`), which is what the Go API requires.
Auth: `X-API-Key: $JOB_SCHEDULER_API_KEY`.

### 14.2 Response parsing

The scheduler answers with a full job object:

```json
{ "job": { "ID": 749, "status": "succeeded", ... }, "success": true }
```

`dispatch_job` parses this into `JobResponse` and returns `job.ID` as a
string; if parsing fails it returns the raw body (some endpoints return direct
output). Non-2xx → `anyhow::bail!` with status and body (errors are **loud**,
never swallowed).

### 14.3 Execution history

```
GET {scheduler}/api/job/{id}/history
→ { "success": true, "data": [ { "status": "succeeded",
     "output": "hello\n", "finishedAt": "…" } … ] }
```

`get_job_history` formats `data[0]` (latest run) as:

```
STATUS: succeeded
FINISHED_AT: 2026-07-02T…
OUTPUT:
hello
```

Empty `data` → `"STATUS: pending"` (the engine's poll loop keys off these
literal `STATUS:` prefixes — see §6.6).

---

## 15. AI-Driven Response Delivery

There is **no hardcoded platform-routing code**. The engine never inspects the
source platform to send anything on the model's behalf; delivery is entirely
the model's responsibility, driven by the RESPONSE DELIVERY section of the
master prompt:

1. The prompt states the origin platform (`{origin_channel}`).
2. The model scans AVAILABLE COMMANDS for a tool capable of reaching that
   platform (e.g. `telegram_sender`, `email_sender`, `notificator`,
   `play_audio`).
3. Missing addressing details (chat ID, email address) are recalled from
   agent_memory (`memory_command "search"` / `context_queries`).
4. The reply is sent via `tool_call`; a successful send finishes the task
   (§6.7 fall-through).
5. Only when no tool can reach the platform does the model return the reply in
   `user_message` alone with `status: "complete"`.

This makes new platforms zero-code: drop a sender executable, register it in
`tools.json`, and the model discovers it from the tool list.

---

## 16. AI Provider Layer

### 16.1 The trait

```rust
#[async_trait]
pub trait AiProvider {
    async fn send_chat(&self, ChatRequest) -> Result<ChatResponse, _>;
    async fn get_embedding(&self, String)  -> Result<Vec<f32>, _>;
}
```

`ChatRequest{model, messages: Vec<{role, content}>, stream:false}` /
`ChatResponse{message}` define one **provider-neutral wire format**; each
provider adapts it to its native API. The engine wraps the chosen provider in
the `ActiveProvider` enum (static dispatch, `Send`-safe futures).

### 16.2 ClaudeProvider — adaptation algorithms

Claude's Messages API differs from the generic format in three ways, each
handled explicitly:

1. **System extraction** — Claude takes `system` as a top-level parameter, not
   a message. All `role=="system"` messages are concatenated (newline-joined)
   into one system string.
2. **Role-alternation merge (Safety Net 1)** — Claude requires strictly
   alternating `user`/`assistant`. NAOKO frequently pushes several consecutive
   `user` messages (memory block, facts block, request, `<tool_result>`…).
   Algorithm: while building the outgoing array, if the incoming role equals
   the last message's role, **merge** the content into it (`"\n\n"`-joined)
   instead of appending.
3. **Trailing-assistant pop (Safety Net 2)** — the conversation must end with
   `user`. A trailing assistant message is popped (prefill is rejected by
   modern Claude models); if that empties the array, a fallback
   `{"role":"user","content":"Please continue."}` is inserted.

Headers: `x-api-key` (marked sensitive), `anthropic-version: 2023-06-01`.
`max_tokens: 4096`. The first `content[0].text` block of the response becomes
`ChatResponse.message.content`. Embeddings are unsupported
(`Err("…does not support native embeddings")`) — memory embeddings live inside
the agent_memory service instead.

### 16.3 Other providers

| Provider | Chat endpoint | Notes |
|---|---|---|
| **OllamaProvider** | `POST {url}/api/chat` | Pass-through of the generic format; embeddings via `POST /api/embeddings` with model `qwen3-embedding:0.6b` |
| **ChatGPTProvider** | OpenAI chat completions | API-key constructor, same trait shape |
| **GeminiProvider** | Google Generative Language API | API-key constructor, same trait shape |

Switching provider is one config field; no code change.

---

## 17. Task Planner (Dormant Feature)

`planner.rs` implements hierarchical task decomposition. It is compiled and
retained, but not wired into the current engine (`enable_planning: false`).

### Data model

```
TaskPlan  { plan_id, user_id, source, goal, subtasks: Vec<SubTask>,
            current_step, created_at/updated_at/completed_at }
SubTask   { id, description, tool_name?, tool_args?(JSON),
            depends_on: Vec<usize>, expected_outcome, actual_outcome?,
            status, error_message?, retry_count, max_retries(=3) }
TaskStatus ∈ {Pending, InProgress, Blocked, Completed, Failed, Skipped}
```

### Dependency-resolution algorithm (topological-order execution)

```
can_execute(subtask) ⇔ status ∈ {Pending, Failed}
                      ∧ ∀ dep ∈ depends_on: dep ∈ completed_ids

get_next_executable_task():
    completed_ids = ids of subtasks with status == Completed
    return first subtask satisfying can_execute
```

This yields a simple DAG scheduler: tasks unblock as their dependencies
complete; failed tasks are retryable up to `max_retries`.
`is_complete()` = all subtasks terminal; `is_successful()` = all terminal
states are Completed/Skipped; `progress_percentage()` for reporting.
Plans persist to `naoko_plans.db` (SQLite) via `PlannerDatabase`, with
LLM-driven `generate_plan` / `refine_plan` helpers using `planning_model`.

---

## 18. Tool Ecosystem

Tools are **external executables** declared in `tools.json`. Each entry gives
the model a `name`, the `executable` path, a `tag`, and a `description` that
doubles as the usage manual (including the JSON-file-argument convention:
`echo '<json>' > /tmp/x.json && tool /tmp/x.json`, with explicit inner-quote
escaping rules).

| Tool | Function |
|---|---|
| `system_stats` | CPU / RAM / kernel / uptime metrics |
| `web_fetcher` | Fetch a URL and extract readable text |
| `email_sender` | SMTP email with HTML + attachments (JSON schema in description) |
| `email_account_saver` | Persist SMTP credentials locally |
| `notificator` | Native desktop notification (`{title, message, timeout_ms}`) |
| `curl` | Arbitrary HTTP — including **self-triggering** NAOKO by POSTing to its own `/api/trigger` (source `internal_curl`), enabling recursive/scheduled agent behavior |
| `play_audio` | Google Cloud TTS → speaker (`{text, voice}`) |
| `youtube_tiktok_media_downloader` | Dual-mode: search (with `search_limit`) or download media |
| `telegram_sender` | Send Markdown Telegram messages to one or many `user_ids` (int64 array) |

Adding a tool = drop a binary + add a JSON entry; no recompilation of NAOKO.
The `tools/` directory in the repo holds the tool sources/binaries.

---

## 19. Model Routing & Cost Optimization

NAOKO splits work across model tiers by cognitive difficulty:

| Role | Model | Cost (per MTok in/out) | Used for |
|---|---|---|---|
| Main reasoning | `claude-sonnet-5` | $3 / $15 (intro $2/$10 to 2026-08-31) | ReAct loop, tool planning, final answers |
| Classification | `claude-haiku-4-5` | $1 / $5 | Question generation (§8), loop supervisor (§10) |
| Summarization | `claude-haiku-4-5` | $1 / $5 | Reserved |
| Planning | `claude-sonnet-4-5` | $3 / $15 | Dormant planner |

Structural cost controls:

- **Front-loaded context** (question generator) reduces the number of
  expensive main-model iterations.
- **Loop prevention** (three layers) eliminates wasted duplicate iterations.
- **Session trimming** caps prompt size at `max_session_messages`.
- **`status:"complete"` short-circuit** (§6.7) avoids a whole extra model pass
  after every successful tool call.
- Supervisor only engages from the second command, so trivial tasks pay
  nothing extra.

---

## 20. Data Stores Summary

| Store | Technology | Contents | Lifetime |
|---|---|---|---|
| agent_memory | external service (per-user graph + vectors) | long-term knowledge, conversation facts | permanent (with dedup/reflection) |
| SessionManager | in-RAM `HashMap` | live conversation windows | until TTL (30 min idle) or restart |
| `naoko_sessions.db` | SQLite + FTS5 | audit log: request, chain-of-thought, answer, summary | until `cleanup_old_sessions` |
| `naoko_plans.db` | SQLite | task plans (dormant) | manual |
| Job scheduler DB | external (Go service) | jobs + execution history | managed by scheduler |

---

## 21. Complete Request Lifecycle — Worked Example

Request: Telegram user `SosoTaE1` sends **"how much is 2 + 2?"**.

```
 1. Telegram bridge → POST /api/trigger
      {source:"telegram", user_id:"SosoTaE1", message:"how much is 2 + 2?"}
      X-API-Key: ****
 2. api.rs: constant-time key check ✓ → allowlist ✓ → queue → 202 Accepted
 3. engine pops event; creates AgentMemoryClient(X-User-Id: SosoTaE1)
 4. session "telegram:SosoTaE1" loaded; system prompt refreshed
 5. Question generator (haiku): needs recipient's Telegram numeric ID
      → searches memory for "Telegram ID" → finds 1698254221
      → injects <pre_searched_facts>
 6. Memory query("how much is 2 + 2?", depth 2) → prior chat context
      → injected as <conversations>
 7. "PLATFORM: telegram\nREQUEST: how much is 2 + 2?" pushed
 8. ReAct #1 (sonnet) returns:
      { "user_message": "2 + 2 = 4 😊",
        "tool_call": { "args": { "command":
          "echo '{\"user_ids\":[1698254221],\"message\":\"2 + 2 = **4** 😊\"}'
           > /tmp/telegram_msg.json && …/sender /tmp/telegram_msg.json",
          "schedule": null } },
        "status": "complete" }
 9. JsonFixer: valid on stage 1. Loop detector: first command → clean.
    Supervisor: skipped (command_count == 0).
10. schedule Null → None → POST scheduler /api/execute
    → {job:{ID:756,status:"succeeded"}} → job_id 756
11. Poll history → "STATUS: succeeded" → <tool_result> pushed,
    job_succeeded = true
12. status=="complete" ∧ job_succeeded → FALL THROUGH (no extra AI pass —
    this is precisely where the old duplicate-send bug lived)
13. Memory store batch: ["user: how much is 2 + 2?", "bot: 2 + 2 = 4 😊"]
    (auto-linked as co-occurring nodes)
14. SessionRecord upserted into SQLite (+FTS summary); SessionManager updated
15. break → "✅ Task complete!" — user already has the message in Telegram
    (the telegram_sender call in step 8 WAS the delivery — no dispatcher)
```

If the model had tried to send a *second* congratulatory message: iteration 2
would hit either the fuzzy-similarity detector (§9.4) or the supervisor's
semantic judgment (§10) and be stopped.

---

## 22. Building, Running & Testing

```bash
# prerequisites: agent_memory on :8081, job scheduler on :3000, .env populated
cargo build                 # compile
cargo test                  # unit tests: loop_detector (4), json_fixer (5),
                            #   session (3), session_db (1), dispatcher, etc.
cargo run                   # starts HTTP :8080 + engine

# smoke test
curl -X POST http://localhost:8080/api/trigger \
  -H "X-API-Key: $NAOKO_API_KEY" -H "Content-Type: application/json" \
  -d '{"source":"telegram","user_id":"SosoTaE1","message":"hello"}'

# helper scripts
scripts/test_agent_memory.sh    # 15-case memory-service test suite
scripts/test_questions.sh       # question-generation demo
```

Key dependencies (`Cargo.toml`): `actix-web` (HTTP), `tokio` (async runtime),
`reqwest` (HTTP client), `serde`/`serde_json`, `rusqlite` (bundled SQLite),
`chrono`, `anyhow`, `async-trait`, `subtle` (constant-time compare), `regex`
(JSON fixer), `urlencoding` (memory queries), `uuid` (planner), `dotenv`.

---

## 23. Project Layout

```
Naoko-core/
├── config.json                  runtime configuration (§5)
├── tools.json                   tool registry (§18)
├── Cargo.toml / Cargo.lock
├── src/
│   ├── main.rs                  bootstrap: config, channel, engine, HTTP
│   ├── api.rs                   POST /api/trigger + auth (§3–4)
│   ├── engine.rs                ReAct loop, master prompt, orchestration (§6)
│   ├── config.rs                typed config + defaults + allowlist (§5)
│   ├── models.rs                shared wire types (ChatRequest, AiResponse, Job*)
│   ├── jobs.rs                  scheduler client (§14)
│   ├── session.rs               in-RAM sessions + trimming (§12)
│   ├── session_db.rs            SQLite + FTS5 persistence (§13)
│   ├── question_generator.rs    proactive info gathering (§8)
│   ├── loop_detector.rs         5 rule-based loop detectors (§9)
│   ├── loop_supervisor.rs       AI watchdog with stop signal (§10)
│   ├── json_fixer.rs            4-stage JSON repair (§11)
│   ├── planner.rs               dormant DAG task planner (§17)
│   ├── lib.rs                   library exports
│   └── providers/
│       ├── ai_trait.rs          AiProvider trait (§16.1)
│       ├── claude.rs            Anthropic adapter + safety nets (§16.2)
│       ├── chatgpt.rs           OpenAI adapter
│       ├── gemini.rs            Google adapter
│       ├── ollama.rs            local models + embeddings
│       ├── agent_memory_client.rs  memory HTTP client (§7)
│       └── mod.rs
├── tools/                       tool executables (telegram_sender, …)
├── scripts/                     test shell scripts
├── docs/                        historical fix-logs & guides
└── presentation/                thesis materials
```

---

*This document describes the codebase as of 2026-07-02 (post agent_memory
migration, loop-supervisor integration, and project reorganization).*
