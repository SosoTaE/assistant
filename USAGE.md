# agent_memory — Usage Guide

Practical guide to building, configuring, running, and integrating `agent_memory`
— an associative long-term memory service for AI agents. For the algorithms and
internals see [DOCUMENTATION_KA.md](DOCUMENTATION_KA.md) (Georgian) and
[SCALING.md](SCALING.md); this file is how to *use* it.

---

## 1. Build

Feature flags decide what's compiled in. The default build is filesystem-only
and pulls in no async/gRPC/HTTP-client dependencies.

```bash
cargo build --release                      # filesystem backend, hash embedder
cargo build --features qdrant              # + Qdrant vector-DB backend
cargo build --features openai              # + OpenAI embeddings AND AI features
cargo build --features voyage              # + Voyage embeddings
cargo build --features "qdrant openai"     # typical production build
cargo test                                 # unit tests
```

- **`openai`** enables *both* OpenAI embeddings *and* every LLM feature
  (topic tagging/routing, `reflect-ai`, `organize`, `dedup` AI-confirm,
  `revise`, `extract_facts`). Without it, those degrade safely to
  untagged/unscoped/no-op — never an error on the write/query path.
- **`qdrant`** enables the Qdrant backend (needed for `backend = "qdrant"`).

---

## 2. Configuration

Settings live in `config.json` (created with defaults on first run). Environment
variables override the file — handy in containers. Key fields:

| Field | Default | Meaning |
|---|---|---|
| `data_dir` | `datas` | Filesystem backend storage root |
| `embedding_dim` | `256` | Embedding vector size (match your model) |
| `backend` | `fs` | `fs` or `qdrant` |
| `qdrant_url` | `http://localhost:6334` | Qdrant gRPC URL |
| `embedding_model` | `hash` | `hash` / `voyage` / `openai` |
| `llm_model` | `gpt-4o-mini` | Chat model for AI features |
| `retrieval_threshold` | `0.25` | Min cosine for a query match |
| `retrieval_size` | `20` | Cap on direct matches per query |
| `dedup_threshold` | `0.92` | Cosine cutoff for "same memory" |
| `connection_threshold` | `3` | Co-occurrences before an auto-link |
| `association_depth` | `1` | Hops followed from matches (0 disables) |
| `auto_tag_topics` | `true` | Assign a topic on every store (needs key) |
| `forget_threshold` | `0.1` | Retention-strength floor for `forget` |
| `recency_half_life_days` | `30` | Recency decay half-life |

**Environment variables:**

```bash
AGENT_MEMORY_CONFIG=config.json        # config file path
AGENT_MEMORY_DATA_DIR=datas            # fs storage root
AGENT_MEMORY_ADDR=127.0.0.1:8080       # HTTP bind address
AGENT_MEMORY_BACKEND=qdrant            # fs | qdrant
AGENT_MEMORY_QDRANT_URL=http://localhost:6334
AGENT_MEMORY_EMBEDDING_MODEL=openai    # hash | voyage | openai
AGENT_MEMORY_AUTH_TOKENS=tok:business  # HTTP auth (see §5)
AGENT_MEMORY_BUSINESS=default          # CLI: which business
AGENT_MEMORY_USER=default              # CLI: which customer
OPENAI_API_KEY=sk-...                  # OpenAI embeddings + AI features
VOYAGE_API_KEY=...                     # Voyage embeddings
```

The Rust binary does **not** auto-load `.env`. Apply it yourself:

```bash
set -a; source .env; set +a
cargo run --features "qdrant openai" -- serve
```

---

## 3. Two-level tenancy: business → customer

Isolation has two levels, matching a SaaS where each **business** serves many
**end-customers**:

- **Business = storage container.** Each business gets a dedicated Qdrant
  collection `memories_<business>` (or filesystem root `<data_dir>/<business>/`).
  Hard separation between businesses.
- **Customer = partition within a business.** Each end-customer is a `user_id`
  payload field (Qdrant) / subdirectory (filesystem) inside the business.

**Backward compatibility:** the `default` business maps to the original
`memories` collection / `<data_dir>/` root, so data stored before per-business
collections keeps loading with no migration.

Where the two ids come from:
- **HTTP API** — business = the value the bearer token maps to; customer =
  `X-User-Id` / `?user=`.
- **CLI** — `AGENT_MEMORY_BUSINESS` and `AGENT_MEMORY_USER`.

---

## 4. Running

### CLI (single business/customer)

```bash
# Store a co-occurring batch (prefix user:/bot: to tag the source)
agent_memory store "user: my name is sandro" "bot: nice to meet you, Sandro"

# Associative retrieval
agent_memory query "what is my name"

# Under a specific business + customer
AGENT_MEMORY_BUSINESS=shopco AGENT_MEMORY_USER=cust1 agent_memory query "last order"
```

### HTTP server + graph viewer

```bash
agent_memory serve                 # binds config bind_addr (default 127.0.0.1:8080)
agent_memory serve 0.0.0.0:8080    # explicit address
```

Open <http://127.0.0.1:8080> for the built-in graph viewer.

> **Secure by default:** the server refuses to bind a non-loopback address
> (e.g. `0.0.0.0`) unless `AGENT_MEMORY_AUTH_TOKENS` is set. Loopback is fine for
> local dev.

---

## 5. Authentication (HTTP API)

Set `AGENT_MEMORY_AUTH_TOKENS` to a comma-separated list of `token:business`
pairs. When set, **every `/api/*` request must send a valid bearer token**, and
the token identifies the business (its own collection):

```bash
export AGENT_MEMORY_AUTH_TOKENS="shopA_secret:shopA,shopB_secret:shopB"
agent_memory serve 0.0.0.0:8080
```

- The **business** comes only from the token (client `?business=`/`X-Business-Id`
  is ignored — no spoofing).
- The **customer** comes from `X-User-Id` / `?user=` (your server sets it per
  end-customer).
- The static viewer at `/` loads without a token; `/api/*` requires one.

In production: inject tokens from a secrets manager, use long random tokens, and
front the service with **TLS** (this service speaks plain HTTP). Put rate
limiting / WAF at the gateway.

---

## 6. CLI command reference

```
store "<text>" ["<text>" ...]     store a co-occurring batch (user:/bot: to tag)
query "<text>" [user|assistant]   associative retrieval, optional source filter
list                              dump all memories
connect <id-a> <id-b> [reason]    explicit link
disconnect <id-a> <id-b>          remove a link
disconnect-all                    remove every connection (keeps nodes)
reflect [threshold]               autonomous similarity self-linking
reflect-ai [threshold] [limit]    LLM judges similar pairs            (needs key)
organize                          LLM designs the whole network       (needs key)
organize-all [max]                repeat organize until connected     (needs key)
dedup [threshold] [noai]          merge duplicates (AI-confirmed unless noai)
revise [threshold]                retire beliefs a newer fact supersedes (needs key)
pin <id> / unpin <id>             protect a memory from forgetting
forget [threshold] [--apply]      evict weak memories (preview unless --apply)
retag                             assign a topic to untagged memories (needs key)
tag <id> <topic> [--remove]       manually set/clear a memory's topic
export [file]                     dump memory as JSON
import <file> [reembed]           restore from an export
suggest [threshold]               candidate links to review
serve ["<addr>"]                  HTTP API + graph viewer
```

Examples:

```bash
agent_memory store "user: i live in tbilisi"
agent_memory list
agent_memory query "where do i live"
agent_memory pin dd91551be361761b          # never forget this one
agent_memory forget                        # preview what would fade
agent_memory forget --apply                # actually evict weak memories
agent_memory tag dd91551be361761b identity # manual topic
agent_memory export backup.json
agent_memory import backup.json            # add reembed if the embedder changed
```

---

## 7. HTTP API reference

All `/api/*` routes are scoped to the request's (business, customer). Send
`Authorization: Bearer <token>` when auth is enabled, and `X-User-Id: <customer>`
(or `?user=`).

| Method | Path | Body / params | Purpose |
|---|---|---|---|
| `GET` | `/` | — | Graph viewer (HTML) |
| `GET` | `/api/query` | `?q=&source=` | Retrieve matches + associations |
| `GET` | `/api/list` | — | All memories |
| `GET` | `/api/graph` | — | `{ nodes, edges }` for the viewer |
| `POST` | `/api/store` | `{ texts: [...] }` | Persist a co-occurring batch |
| `POST` | `/api/connect` | `{ source, target, reason? }` | Add a link |
| `POST` | `/api/disconnect` | `{ source, target }` | Remove a link |
| `POST` | `/api/disconnect_all` | `{}` | Remove every connection |
| `POST` | `/api/reflect` | `{ threshold? }` | Autonomous self-linking |
| `POST` | `/api/reflect_ai` | `{ threshold?, limit? }` | LLM judges pairs |
| `POST` | `/api/organize` | `{}` | LLM designs the network |
| `POST` | `/api/organize_all` | `{ max_iterations? }` | Repeat organize |
| `POST` | `/api/dedup` | `{ threshold?, ai? }` | Merge duplicates |
| `POST` | `/api/revise` | `{ threshold? }` | Retire superseded beliefs |
| `POST` | `/api/pin` | `{ id, pinned? }` | Protect / unprotect |
| `POST` | `/api/forget` | `{ threshold?, apply? }` | Evict weak (preview unless apply) |
| `POST` | `/api/retag` | `{}` | Tag untagged memories |
| `POST` | `/api/tag` | `{ id, topic, remove? }` | Set/clear one memory's topic |
| `GET` | `/api/suggest` | `?threshold=&limit=` | Candidate links |
| `GET` | `/api/export` | — | The customer's memory as JSON |
| `POST` | `/api/import` | `?reembed=` + export body | Restore |

### curl examples

```bash
BASE=http://127.0.0.1:8080
AUTH='-H Authorization:Bearer shopA_secret -H X-User-Id:cust1'

# store
curl -s $AUTH -X POST $BASE/api/store -H 'Content-Type: application/json' \
  -d '{"texts":["user: my name is sandro","bot: hi sandro"]}'

# query
curl -s $AUTH "$BASE/api/query?q=what%20is%20my%20name"

# pin / forget preview
curl -s $AUTH -X POST $BASE/api/pin -H 'Content-Type: application/json' -d '{"id":"<id>"}'
curl -s $AUTH -X POST $BASE/api/forget -H 'Content-Type: application/json' -d '{"apply":false}'

# export / import
curl -s $AUTH $BASE/api/export > backup.json
curl -s $AUTH -X POST "$BASE/api/import?reembed=false" \
  -H 'Content-Type: application/json' --data-binary @backup.json
```

---

## 8. The integration loop (chat app)

On each turn: **retrieve before generating, store after.**

1. **Retrieve** — `GET /api/query?q=<user message>` for the customer; prepend the
   returned memories to your LLM prompt as context.
2. **Generate** — call your LLM with the memories + the user message.
3. **Store** — `POST /api/store` with both the user message and the assistant
   reply (as one batch) so they co-occur and connect.

A complete, dependency-free reference lives in
[examples/chat_service.py](examples/chat_service.py); see
[INTEGRATION.md](INTEGRATION.md) for details.

---

## 9. Embedders

- **`hash`** (default) — offline, deterministic feature-hash. No key, no network.
  Matches *words, not meaning* — good for demos, weak for paraphrase/multilingual.
- **`voyage` / `openai`** — real semantic embeddings via API. Set
  `embedding_model` accordingly, build with the matching feature, and provide the
  key. **Use one of these for any real (multilingual) product.** Set
  `embedding_dim` to the model's output size (e.g. `1536` for
  `text-embedding-3-small`).

> ⚠️ On an embedding-API failure the current code falls back to the hash
> embedder. If your store is built with semantic vectors, a transient outage will
> write a mis-embedded node. For production, prefer failing/retrying the write
> over storing a hash-embedded node in a semantic store.

---

## 10. Backends

- **Filesystem** (`backend = "fs"`, default) — one JSON file per memory under
  `<data_dir>/<business>/<customer>/`. Simple, inspectable, git-diffable. Best up
  to a few thousand memories; run a single replica.
- **Qdrant** (`backend = "qdrant"`, `--features qdrant`) — one collection per
  business (`memories_<business>`), partitioned by `user_id` with an HNSW index.
  Scales to many customers; app replicas become stateless. Connection passes
  (`reflect`/`suggest`/`dedup`/`revise`) are batched into single round-trips.

Start Qdrant + app together:

```bash
docker compose --profile scale up --build   # app (qdrant feature) + Qdrant server
```

---

## 11. Docker

```bash
docker compose up --build                    # filesystem backend
docker compose --profile scale up --build    # Qdrant backend
```

The image is distroless and non-root, binds `0.0.0.0:8080`, and persists to a
named volume. Since binding `0.0.0.0` triggers the secure-by-default check,
provide `AGENT_MEMORY_AUTH_TOKENS` (e.g. via `env_file: .env`).

---

## 12. Production checklist

- [ ] `backend = "qdrant"`, built `--features "qdrant openai"`.
- [ ] `embedding_model = "openai"` (or `voyage`) + key; `embedding_dim` matches.
- [ ] `AGENT_MEMORY_AUTH_TOKENS` set (per-business tokens) from a secrets manager.
- [ ] TLS + rate limiting / WAF at a gateway in front of the service.
- [ ] Scheduled maintenance: `dedup`, `revise`, `forget`, `retag`/`organize`.
- [ ] Backups: periodic `GET /api/export` per customer; test restore.
- [ ] Monitoring for LLM cost (tagging on store + routing on query are per-message).
