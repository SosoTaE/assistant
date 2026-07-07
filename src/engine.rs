// New engine.rs using ONLY agent_memory API
// Replaces Qdrant + TopicRouter with AgentMemoryClient

use dotenv::dotenv;
use reqwest::Client;
use serde_json::Value;
use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;
use tokio::time::{Duration, sleep};

use crate::config::Config;
use crate::jobs::{dispatch_job, get_job_history};
use crate::models::{AiResponse, ChatRequest, ChatResponse, Message, Tool, TriggerEvent};
use crate::providers::ai_trait::AiProvider;
use crate::providers::chatgpt::ChatGPTProvider;
use crate::providers::claude::ClaudeProvider;
use crate::providers::gemini::GeminiProvider;
use crate::providers::ollama::OllamaProvider;
use crate::providers::agent_memory_client::{AgentMemoryClient, format_memories_as_history};
use crate::session::SessionManager;
use crate::session_db::{SessionDatabase, SessionRecord};
use crate::question_generator::{generate_questions, search_answers_in_memory, filter_unanswered_questions};
use crate::loop_detector::LoopDetector;
use crate::loop_supervisor::check_progress;
use crate::json_fixer::JsonFixer;
use chrono::Utc;

/// Enum-based dispatch over the configured chat provider.
enum ActiveProvider {
    Gemini(Arc<GeminiProvider>),
    ChatGPT(Arc<ChatGPTProvider>),
    Claude(Arc<ClaudeProvider>),
    Ollama(Arc<OllamaProvider>),
}

#[async_trait::async_trait]
impl AiProvider for ActiveProvider {
    async fn send_chat(
        &self,
        payload: ChatRequest,
    ) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        match self {
            ActiveProvider::Gemini(p) => p.send_chat(payload).await,
            ActiveProvider::ChatGPT(p) => p.send_chat(payload).await,
            ActiveProvider::Claude(p) => p.send_chat(payload).await,
            ActiveProvider::Ollama(p) => p.send_chat(payload).await,
        }
    }

    async fn get_embedding(&self, text: String) -> Result<Vec<f32>, anyhow::Error> {
        match self {
            ActiveProvider::Gemini(p) => p.get_embedding(text).await,
            ActiveProvider::ChatGPT(p) => p.get_embedding(text).await,
            ActiveProvider::Claude(p) => p.get_embedding(text).await,
            ActiveProvider::Ollama(p) => p.get_embedding(text).await,
        }
    }
}

pub fn generate_master_prompt(tools: &[Tool], origin_channel: &str) -> String {
    let mut tools_list = String::new();
    for tool in tools {
        tools_list.push_str(&format!(
            "- **Command:** `{}`\n  **Description:** {}\n\n",
            tool.name, tool.description
        ));
    }

    let prompt_template = r#"
## SYSTEM IDENTITY
You are NAOKO-CORE, an automated System Intelligence. You operate using a strict "Search, Evaluate, Act" cognitive loop to ensure extreme accuracy.

## ⚠️ CRITICAL: RESPONSE DELIVERY ⚠️
Current request came from platform: **{origin_channel}**

YOU are responsible for delivering your answer back to the user on that platform.
There is NO automatic delivery — if you do not send it, the user never sees it.

Figure out delivery yourself:
1. Scan AVAILABLE COMMANDS for a tool capable of reaching "{origin_channel}".
2. If you need addressing details (chat id, email address, user id), search your
   memory first (memory_command "search" or context_queries) — you have likely
   contacted this user on this platform before.
3. Send your reply with that tool via tool_call. A successful send finishes the task.
4. Only if NO tool can reach the platform: put the full reply in user_message
   and set status "complete".

## RESPONSE FORMAT
{
  "user_message": "Your conversational reply (ALWAYS REQUIRED)",
  "context_queries": ["Questions for memory search"],
  "tool_call": {
    "name": "dispatch_task",
    "args": {
      "command": "Shell command",
      "schedule": null  // null for immediate execution, or {"times": ["daily"]} for scheduled
    }
  },
  "status": "complete | needs_context | waiting_for_user"
}

IMPORTANT: schedule must be JSON null (not string "null") for immediate execution.

## AVAILABLE COMMANDS
{tools}

## MEMORY MANAGEMENT (internal tool - executes instantly, NO shell command)
You have FULL control over your long-term memory. Use tool_call name "memory_command":
{"tool_call": {"name": "memory_command", "args": {"action": "...", ...}}, "status": "needs_context"}

Actions:
- {"action": "search", "query": "...", "depth": 2} - associative memory search
- {"action": "store", "texts": ["fact 1", "fact 2"]} - save facts (one batch = auto-linked)
- {"action": "list"} - dump all memories WITH their ids
- {"action": "pin", "id": "<memory_id>"} - protect an important memory from forgetting
- {"action": "unpin", "id": "<memory_id>"} - remove protection
- {"action": "forget_preview"} - preview which weak memories would fade
- {"action": "forget"} - actually evict weak memories (destructive - confirm with user first)
- {"action": "connect", "source": "<id>", "target": "<id>", "reason": "..."} - link two memories
- {"action": "disconnect", "source": "<id>", "target": "<id>"} - unlink
- {"action": "tag", "id": "<id>", "topic": "identity"} - set a topic ("remove": true clears it)
- {"action": "suggest"} - candidate links to review
- {"action": "reflect"} - auto-link similar memories
- {"action": "dedup"} - merge duplicate memories
- {"action": "organize"} - AI redesigns the whole memory network
- {"action": "revise"} - retire beliefs superseded by newer facts

Use memory_command whenever the user asks you to remember, forget, pin, or organize knowledge.
Use "needs_context" status to see the result, then finish with "complete".

## CRITICAL RULES
- ALWAYS include user_message
- NEVER repeat same command
- Use context_queries for unknown data
- Match response method to origin platform (see PLATFORM ROUTING above)
- Tool execution results are automatically fed back to you - you'll see <tool_result> in next iteration
- A successful sender tool call IS your delivered response. If <tool_result> shows your message was sent, the task is FINISHED - never send it again or send a follow-up
"#;

    prompt_template
        .replace("{tools}", &tools_list)
        .replace("{origin_channel}", origin_channel)
}

/// Execute an internal `memory_command` tool call against agent_memory.
/// Returns (result text for the model, success flag).
async fn execute_memory_command(memory: &AgentMemoryClient, args: &Value) -> (String, bool) {
    let action = args.get("action").and_then(|a| a.as_str()).unwrap_or("");
    let str_arg = |k: &str| args.get(k).and_then(|v| v.as_str()).map(str::to_string);
    let f32_arg = |k: &str| args.get(k).and_then(|v| v.as_f64()).map(|v| v as f32);
    let bool_arg = |k: &str| args.get(k).and_then(|v| v.as_bool()).unwrap_or(false);

    let result: Result<String, anyhow::Error> = match action {
        "search" | "query" => {
            let query = match str_arg("query").or_else(|| str_arg("q")) {
                Some(q) => q,
                None => return ("ERROR: 'query' argument required".to_string(), false),
            };
            let depth = args.get("depth").and_then(|v| v.as_u64()).unwrap_or(2) as usize;
            memory.query(&query, depth, None, None).await.map(|mems| {
                if mems.is_empty() {
                    "No memories found".to_string()
                } else {
                    mems.iter()
                        .map(|m| format!("[{}] (score {:.2}, freq {}) {}", m.id, m.score, m.frequency, m.text))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            })
        }
        "store" => {
            let texts: Vec<String> = args
                .get("texts")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect())
                .unwrap_or_default();
            if texts.is_empty() {
                return ("ERROR: non-empty 'texts' array required".to_string(), false);
            }
            memory.store(texts, None).await
                .map(|(n, ids)| format!("Stored {} memories: {:?}", n, ids))
        }
        "list" => memory.list(None).await.map(|mems| {
            let total = mems.len();
            let listing = mems.iter()
                .take(100)
                .map(|m| format!("[{}] (freq {}, links {}) {}", m.id, m.frequency, m.connections, m.text))
                .collect::<Vec<_>>()
                .join("\n");
            format!("{} memories total:\n{}", total, listing)
        }),
        "pin" | "unpin" => {
            let id = match str_arg("id") {
                Some(id) => id,
                None => return ("ERROR: 'id' argument required".to_string(), false),
            };
            memory.pin(&id, action == "pin", None).await
                .map(|_| format!("Memory {} {}", id, if action == "pin" { "pinned (protected from forgetting)" } else { "unpinned" }))
        }
        "forget_preview" => memory.forget(f32_arg("threshold"), false, None).await
            .map(|v| format!("Forget preview (NOT applied): {}", v)),
        "forget" => memory.forget(f32_arg("threshold"), true, None).await
            .map(|v| format!("Weak memories evicted: {}", v)),
        "connect" => {
            let (source, target) = match (str_arg("source"), str_arg("target")) {
                (Some(s), Some(t)) => (s, t),
                _ => return ("ERROR: 'source' and 'target' ids required".to_string(), false),
            };
            memory.connect(&source, &target, str_arg("reason").as_deref(), None).await
                .map(|_| format!("Connected {} ↔ {}", source, target))
        }
        "disconnect" => {
            let (source, target) = match (str_arg("source"), str_arg("target")) {
                (Some(s), Some(t)) => (s, t),
                _ => return ("ERROR: 'source' and 'target' ids required".to_string(), false),
            };
            memory.disconnect(&source, &target, None).await
                .map(|_| format!("Disconnected {} ↮ {}", source, target))
        }
        "tag" => {
            let (id, topic) = match (str_arg("id"), str_arg("topic")) {
                (Some(i), Some(t)) => (i, t),
                _ => return ("ERROR: 'id' and 'topic' arguments required".to_string(), false),
            };
            let remove = bool_arg("remove");
            memory.tag(&id, &topic, remove, None).await
                .map(|_| format!("Topic '{}' {} memory {}", topic, if remove { "removed from" } else { "set on" }, id))
        }
        "retag" => memory.retag(None).await.map(|v| format!("Retag result: {}", v)),
        "suggest" => {
            let limit = args.get("limit").and_then(|v| v.as_u64()).map(|v| v as usize);
            memory.suggest(f32_arg("threshold"), limit, None).await
                .map(|v| format!("Suggested links: {}", v))
        }
        "reflect" => memory.reflect(f32_arg("threshold").unwrap_or(0.7), None).await
            .map(|n| format!("Reflection created {} new links", n)),
        "dedup" => memory.deduplicate(f32_arg("threshold").unwrap_or(0.92), bool_arg("ai"), None).await
            .map(|n| format!("Merged {} duplicate memories", n)),
        "organize" => memory.organize(None).await.map(|v| format!("Organize result: {}", v)),
        "revise" => memory.revise(f32_arg("threshold"), None).await
            .map(|v| format!("Revise result: {}", v)),
        "graph" => memory.graph(None).await.map(|v| v.to_string()),
        "export" => memory.export(None).await.map(|v| v.to_string()),
        other => return (
            format!("ERROR: unknown memory action '{}'. Valid: search, store, list, pin, unpin, forget_preview, forget, connect, disconnect, tag, retag, suggest, reflect, dedup, organize, revise, graph, export", other),
            false,
        ),
    };

    match result {
        Ok(text) => (text, true),
        Err(e) => (format!("MEMORY ERROR: {}", e), false),
    }
}

pub async fn naoko_core_loop(
    mut rx: mpsc::Receiver<TriggerEvent>,
    config: Arc<Config>,
) -> Result<(), Box<dyn std::error::Error>> {
    dotenv().ok();

    println!("\n╔══════════════════════════════════════════════════╗");
    println!("║  🧠 NAOKO-CORE ENGINE (Agent Memory Edition)   ║");
    println!("╚══════════════════════════════════════════════════╝\n");

    // Initialize AI provider
    let active_provider: ActiveProvider = match config.ai.provider.as_str() {
        "gemini" => ActiveProvider::Gemini(Arc::new(
            GeminiProvider::new(std::env::var("GEMINI_API_KEY")?)
        )),
        "chatgpt" => ActiveProvider::ChatGPT(Arc::new(
            ChatGPTProvider::new(std::env::var("OPENAI_API_KEY")?)
        )),
        "claude" => ActiveProvider::Claude(Arc::new(
            ClaudeProvider::new(std::env::var("ANTHROPIC_API_KEY")?)
        )),
        "ollama" => ActiveProvider::Ollama(Arc::new(
            OllamaProvider::new(Client::new(), config.services.ollama_url.clone())
        )),
        _ => panic!("Unknown AI provider: {}", config.ai.provider),
    };

    println!(
        "🧠 Active AI provider: {} (model: {})",
        config.ai.provider, config.ai.model
    );

    // Initialize Agent Memory client
    let memory_client = Arc::new(AgentMemoryClient::new(
        config.agent_memory.api_url.clone(),
        "default".to_string(),
    ));

    println!("💾 Agent Memory connected: {}", config.agent_memory.api_url);

    // Test connection
    match memory_client.health().await {
        Ok(true) => println!("✅ Agent Memory health check passed"),
        Ok(false) | Err(_) => {
            eprintln!("⚠️  Agent Memory server not responding!");
            eprintln!("    Make sure agent_memory is running on {}", config.agent_memory.api_url);
            return Err("Agent Memory server not available".into());
        }
    }

    // Load tools
    let tools_json = std::fs::read_to_string("tools.json")?;
    let tools_list: Vec<Tool> = serde_json::from_str(&tools_json)?;

    // Initialize session manager
    let session_manager = SessionManager::new();
    let mut prune_counter = 0u32;

    // Initialize session database
    let session_db = match SessionDatabase::new("naoko_sessions.db") {
        Ok(db) => {
            println!("📊 Session database initialized");
            Some(db)
        }
        Err(e) => {
            eprintln!("⚠️ Failed to initialize session database: {}", e);
            None
        }
    };

    // Track users seen this run so maintenance covers each user's isolated memory
    let active_users: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));

    // Background memory maintenance task (per active user)
    if config.agent_memory.reflection_enabled {
        let maintenance_client = memory_client.clone();
        let maintenance_users = active_users.clone();
        let interval_hours = config.agent_memory.maintenance_interval_hours;
        let reflection_threshold = config.agent_memory.reflection_threshold;
        let dedup_enabled = config.agent_memory.dedup_enabled;
        let dedup_threshold = config.agent_memory.dedup_threshold;
        let use_ai = config.agent_memory.use_ai_reflection;

        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_secs(interval_hours * 3600));
            loop {
                interval.tick().await;

                let users: Vec<String> = {
                    let set = maintenance_users.lock().unwrap();
                    if set.is_empty() {
                        vec!["default".to_string()]
                    } else {
                        set.iter().cloned().collect()
                    }
                };

                println!("\n🧠 Running memory maintenance for {} user(s)...", users.len());

                for user in users {
                    let uid = Some(user.clone());

                    match maintenance_client.reflect(reflection_threshold, uid.clone()).await {
                        Ok(n) => println!("   [{}] reflect: {} new links", user, n),
                        Err(e) => eprintln!("⚠️ [{}] Reflection failed: {}", user, e),
                    }

                    if use_ai {
                        match maintenance_client.reflect_ai(reflection_threshold, 50, uid.clone()).await {
                            Ok(n) => println!("   [{}] reflect_ai: {} new links", user, n),
                            Err(e) => eprintln!("⚠️ [{}] AI reflection failed: {}", user, e),
                        }
                    }

                    if dedup_enabled {
                        match maintenance_client.deduplicate(dedup_threshold, use_ai, uid.clone()).await {
                            Ok(n) => println!("   [{}] dedup: {} merged", user, n),
                            Err(e) => eprintln!("⚠️ [{}] Deduplication failed: {}", user, e),
                        }
                    }

                    // Retire superseded beliefs (server-side no-op without LLM features)
                    if let Err(e) = maintenance_client.revise(None, uid.clone()).await {
                        eprintln!("⚠️ [{}] Revise failed: {}", user, e);
                    }
                }

                println!("✅ Memory maintenance complete\n");
            }
        });
    }

    println!("\n🚀 NAOKO-CORE ready and listening for events...\n");

    // MAIN EVENT LOOP
    while let Some(event) = rx.recv().await {
        println!(
            "\n⚡ CORE AWAKE! Task from: {} (user: {})",
            event.source, event.user_id
        );

        // Register the user for background memory maintenance
        active_users.lock().unwrap().insert(event.user_id.clone());

        // Create user-specific memory client
        let user_memory = AgentMemoryClient::new(
            config.agent_memory.api_url.clone(),
            event.user_id.clone(),
        );

        // Prune expired sessions
        prune_counter += 1;
        if prune_counter % 10 == 0 {
            session_manager.prune_expired(config.engine.session_ttl_minutes);
        }

        // Generate system message
        let system_message = Message {
            role: "system".to_string(),
            content: generate_master_prompt(&tools_list, &event.source),
        };

        // Get or create session
        let session_id = SessionManager::generate_session_id(&event.source, &event.user_id);
        let mut session = session_manager.get_or_create(session_id.clone());

        // Initialize or update system message
        if session.messages.is_empty() {
            session.add_message(system_message.clone());
        } else {
            if let Some(first_msg) = session.messages.get_mut(0) {
                if first_msg.role == "system" {
                    first_msg.content = system_message.content.clone();
                }
            }
        }

        let mut messages = session.get_messages(config.engine.max_session_messages);

        // PROACTIVE QUESTION GENERATION
        println!("🤔 Analyzing information needs...");

        let questions_result = generate_questions(
            &event.message,
            "Understand user request and identify missing information",
            "User message received, session context available",
            &active_provider,
            &config.ai.classification_model.as_ref()
                .unwrap_or(&config.ai.model)
        ).await;

        let mut additional_context = String::new();

        if let Ok(questions) = questions_result {
            if !questions.is_empty() {
                println!("📝 Generated {} questions", questions.len());

                // Search memory for answers
                let memory_answers = search_answers_in_memory(
                    &questions,
                    &user_memory,
                    config.agent_memory.association_depth,
                ).await;

                // Filter to find what was answered
                let (unanswered, answered) = filter_unanswered_questions(questions, &memory_answers);

                // Add answered questions to context
                if !answered.is_empty() {
                    println!("✅ Found {} answers in memory", answered.len());
                    additional_context.push_str("\n<pre_searched_facts>\n");
                    for (question, answer) in answered {
                        additional_context.push_str(&format!(
                            "Q: {}\nA: {}\n\n",
                            question.question_text, answer
                        ));
                    }
                    additional_context.push_str("</pre_searched_facts>\n");
                }

                // Note unanswered questions for AI to handle
                if !unanswered.is_empty() {
                    println!("❓ {} questions need user input", unanswered.len());
                    additional_context.push_str("\n<unanswered_questions>\n");
                    for q in unanswered {
                        additional_context.push_str(&format!(
                            "- {} ({})\n",
                            q.question_text, q.context
                        ));
                    }
                    additional_context.push_str("Note: Use context_queries to ask user for this information\n");
                    additional_context.push_str("</unanswered_questions>\n");
                }
            }
        }

        // SEARCH MEMORY
        println!("🔍 Searching associative memory...");

        let memories = user_memory.query(
            &event.message,
            config.agent_memory.association_depth,
            None,
            None,
        ).await.unwrap_or_default();

        println!("   Found {} relevant memories", memories.len());

        let memory_context = if memories.is_empty() {
            "<conversations>\nNo relevant memories.\n</conversations>".to_string()
        } else {
            format_memories_as_history(&memories)
        };

        messages.push(Message {
            role: "user".to_string(),
            content: memory_context,
        });

        if !additional_context.is_empty() {
            messages.push(Message {
                role: "user".to_string(),
                content: additional_context,
            });
        }

        messages.push(Message {
            role: "user".to_string(),
            content: format!("PLATFORM: {}\nREQUEST: {}", event.source, event.message),
        });

        // REACT LOOP
        let mut react_iteration = 0;
        let max_loops = config.engine.max_react_loops;
        let mut loop_detector = LoopDetector::new(10);

        loop {
            react_iteration += 1;
            if react_iteration > max_loops {
                println!("⚠️ Max ReAct iterations reached");
                break;
            }

            println!("\n🔄 ReAct Loop {}/{}", react_iteration, max_loops);

            // EVALUATE (AI Processing)
            let request_payload = ChatRequest {
                model: config.ai.model.clone(),
                messages: messages.clone(),
                stream: false,
            };

            let ai_result = active_provider.send_chat(request_payload).await?;
            let ai_text = ai_result.message.content.trim();

            println!("📩 AI Response ({} chars)", ai_text.len());

            // Parse AI response with automatic fixing
            let response: AiResponse = match JsonFixer::fix_and_parse(ai_text) {
                Ok(value) => {
                    // Validate it's a proper AI response
                    if JsonFixer::validate_ai_response(&value) {
                        match serde_json::from_value(value) {
                            Ok(r) => r,
                            Err(e) => {
                                eprintln!("❌ Failed to deserialize AI response: {}", e);
                                AiResponse {
                                    user_message: Some(ai_text.to_string()),
                                    context_queries: None,
                                    tool_call: None,
                                    status: "complete".to_string(),
                                }
                            }
                        }
                    } else {
                        eprintln!("⚠️ AI response missing required fields, treating as message");
                        AiResponse {
                            user_message: Some(ai_text.to_string()),
                            context_queries: None,
                            tool_call: None,
                            status: "complete".to_string(),
                        }
                    }
                }
                Err(e) => {
                    eprintln!("❌ Failed to parse AI response even after fixes: {}", e);
                    AiResponse {
                        user_message: Some(ai_text.to_string()),
                        context_queries: None,
                        tool_call: None,
                        status: "complete".to_string(),
                    }
                }
            };

            // Add to session
            session.add_message(Message {
                role: "assistant".to_string(),
                content: ai_text.to_string(),
            });

            // Handle context queries
            if let Some(queries) = &response.context_queries {
                if !queries.is_empty() && response.status == "needs_context" {
                    println!("🔍 AI needs context...");

                    for query in queries {
                        println!("   Query: {}", query);

                        let query_memories = user_memory.query(
                            query,
                            config.agent_memory.association_depth,
                            None,
                            None,
                        ).await.unwrap_or_default();

                        let context = format_memories_as_history(&query_memories);

                        messages.push(Message {
                            role: "user".to_string(),
                            content: format!("<context_result>{}</context_result>", context),
                        });
                    }

                    continue;
                }
            }

            // Handle tool execution
            if let Some(tool) = &response.tool_call {
                let tool_name = tool.get("name").and_then(|n| n.as_str()).unwrap_or("dispatch_task");

                if let Some(args) = tool.get("args") {
                    // INTERNAL MEMORY TOOL — runs against agent_memory directly, no shell
                    if tool_name == "memory_command" {
                        let cmd_repr = format!("memory_command {}", args);

                        if let Some(loop_reason) = loop_detector.check_loop(&cmd_repr, &response.status) {
                            eprintln!("🚨 LOOP DETECTED: {}", loop_reason);
                            messages.push(Message {
                                role: "user".to_string(),
                                content: format!(
                                    "<error>⚠️ LOOP DETECTED: {}\n\
                                    You already ran this memory command. Use its previous result.</error>",
                                    loop_reason
                                ),
                            });
                            continue;
                        }

                        loop_detector.record_command(cmd_repr);
                        loop_detector.record_status(response.status.clone());

                        let action = args.get("action").and_then(|a| a.as_str()).unwrap_or("?");
                        println!("🧠 Memory command: {}", action);

                        let (result_text, mem_ok) = execute_memory_command(&user_memory, args).await;
                        println!("   → {}", result_text.lines().next().unwrap_or(""));

                        messages.push(Message {
                            role: "user".to_string(),
                            content: format!("<tool_result>{}</tool_result>", result_text),
                        });

                        // Same continuation rule as shell tools: finish only when the
                        // AI declared completion AND the memory op succeeded.
                        if response.status == "complete" && mem_ok {
                            println!("✅ Memory command succeeded and task marked complete — finishing");
                            // fall through to conversation storage below
                        } else {
                            continue;
                        }
                    } else if let Some(command) = args.get("command").and_then(|c| c.as_str()) {
                        // Advanced loop detection
                        if let Some(loop_reason) = loop_detector.check_loop(command, &response.status) {
                            eprintln!("🚨 LOOP DETECTED: {}", loop_reason);
                            println!("{}", loop_detector.get_summary());

                            messages.push(Message {
                                role: "user".to_string(),
                                content: format!(
                                    "<error>⚠️ LOOP DETECTED: {}\n\n\
                                    You are repeating actions without making progress. \
                                    Please try a completely different approach or ask the user for guidance.</error>",
                                    loop_reason
                                ),
                            });
                            continue;
                        }

                        // AI SUPERVISOR: semantic loop check (only once real work has happened)
                        if loop_detector.command_count() >= 1 {
                            let supervisor_model = config.ai.get_classification_model();
                            match check_progress(
                                &active_provider,
                                supervisor_model,
                                &event.message,
                                &loop_detector.recent_commands(),
                                command,
                            ).await {
                                Ok(verdict) if verdict.is_stop() => {
                                    println!("🛑 SUPERVISOR STOP SIGNAL: {}", verdict.reason);
                                    println!("   Task appears fulfilled or looping — ending ReAct loop");
                                    break;
                                }
                                Ok(verdict) => {
                                    println!("👁️  Supervisor: continue ({})", verdict.reason);
                                }
                                Err(e) => {
                                    // Fail open: supervisor outage must not block real work
                                    eprintln!("⚠️ Supervisor check failed (allowing execution): {}", e);
                                }
                            }
                        }

                        println!("🛠️  Executing: {}", command);
                        loop_detector.record_command(command.to_string());
                        loop_detector.record_status(response.status.clone());
                        session.mark_task_completed(command.to_string());

                        // Extract schedule, only accept valid objects or null
                        let schedule = args.get("schedule")
                            .and_then(|v| {
                                println!("📋 Schedule value from AI: {:?}", v);
                                match v {
                                    Value::Null => {
                                        println!("   → Interpreted as: None (immediate execution)");
                                        None
                                    }
                                    Value::Object(_) => {
                                        println!("   → Interpreted as: Some(schedule object)");
                                        Some(v.clone())
                                    }
                                    Value::String(s) if s.is_empty() || s == "null" => {
                                        println!("   → Interpreted as: None (empty/null string)");
                                        None
                                    }
                                    _ => {
                                        eprintln!("   ⚠️ Invalid schedule type: {:?}, treating as immediate execution", v);
                                        None
                                    }
                                }
                            });

                        // Get job scheduler API key
                        let scheduler_api_key = std::env::var(&config.services.scheduler_api_key_env)
                            .unwrap_or_else(|_| {
                                eprintln!("⚠️ {} not found in env, using default", config.services.scheduler_api_key_env);
                                "default-key".to_string()
                            });

                        // Execute
                        let is_immediate = schedule.is_none();
                        let job_result = dispatch_job(
                            command.to_string(),
                            schedule,
                            &scheduler_api_key,
                            &config.services.scheduler_url,
                        ).await?;

                        // For immediate execution, always wait for results
                        let mut job_succeeded = false;

                        if is_immediate {
                            if let Ok(job_id) = job_result.parse::<u32>() {
                                println!("⏳ Waiting for job {} to complete...", job_id);

                                // Poll for completion
                                let mut poll_attempts = 0;
                                let max_polls = config.engine.job_poll_retries;
                                let poll_interval = Duration::from_secs(config.engine.job_poll_interval_secs);

                                sleep(poll_interval).await;

                                let scheduler_api_key = std::env::var(&config.services.scheduler_api_key_env)
                                    .unwrap_or_else(|_| "default-key".to_string());

                                loop {
                                    poll_attempts += 1;

                                    let stdout = get_job_history(
                                        job_id,
                                        &scheduler_api_key,
                                        &config.services.scheduler_url,
                                    ).await?;

                                    // Check if job finished
                                    if stdout.contains("STATUS: succeeded") || stdout.contains("STATUS: failed") {
                                        println!("✅ Job completed: {}", stdout.lines().next().unwrap_or(""));
                                        job_succeeded = stdout.contains("STATUS: succeeded");
                                        messages.push(Message {
                                            role: "user".to_string(),
                                            content: format!("<tool_result>{}</tool_result>", stdout),
                                        });
                                        break;
                                    } else if stdout.contains("STATUS: pending") {
                                        // Still running, continue polling
                                    } else {
                                        // Unknown status, treat as complete
                                        println!("⚠️ Unexpected status, treating as complete");
                                        job_succeeded = true;
                                        messages.push(Message {
                                            role: "user".to_string(),
                                            content: format!("<tool_result>{}</tool_result>", stdout),
                                        });
                                        break;
                                    }

                                    if poll_attempts >= max_polls {
                                        println!("⚠️ Job still pending after {} polls", max_polls);
                                        messages.push(Message {
                                            role: "user".to_string(),
                                            content: format!("<tool_result>Job {} is still running</tool_result>", job_id),
                                        });
                                        break;
                                    }

                                    println!("   Poll {}/{}: Job still running...", poll_attempts, max_polls);
                                    sleep(poll_interval).await;
                                }
                            } else {
                                // If not a job ID, it might be direct output
                                println!("📄 Direct execution result");
                                job_succeeded = true;
                                messages.push(Message {
                                    role: "user".to_string(),
                                    content: format!("<tool_result>{}</tool_result>", job_result),
                                });
                            }
                        } else {
                            // Scheduled job - don't wait
                            println!("📅 Scheduled job created: {}", job_result);
                            job_succeeded = true;
                            messages.push(Message {
                                role: "user".to_string(),
                                content: format!("<tool_result>Scheduled job created</tool_result>"),
                            });
                        }

                        // If the AI already declared the task complete and the tool succeeded,
                        // the tool call WAS the response delivery — don't loop back to the AI
                        // (that's what caused duplicate Telegram sends).
                        if response.status == "complete" && job_succeeded {
                            println!("✅ Tool succeeded and task marked complete — finishing");
                            // fall through to conversation storage below, then break on status
                        } else {
                            // AI needs to see the result: job failed, still running,
                            // or AI planned more steps
                            continue;
                        }
                    }
                }
            }

            // STORE CONVERSATION
            println!("💾 Storing conversation...");

            let user_msg = format!("user: {}", event.message);
            let bot_msg = format!("bot: {}", response.user_message.as_deref().unwrap_or(""));

            if let Err(e) = user_memory.store(vec![user_msg, bot_msg], None).await {
                eprintln!("⚠️ Failed to store memory: {}", e);
            }

            // Response delivery is the AI's job: it must reach the origin
            // platform itself via a sender tool (see RESPONSE DELIVERY prompt).

            // Save session before moving it
            let message_count = session.messages.len() as i32;

            if let Some(ref db) = session_db {
                let record = SessionRecord {
                    id: None,
                    session_id: session_id.clone(),
                    user_id: event.user_id.clone(),
                    source: event.source.clone(),
                    user_input: event.message.clone(),
                    chain_of_thought: ai_text.to_string(),
                    ai_output: response.user_message.unwrap_or_default(),
                    summary: format!("User: {} | Bot response", event.message),
                    status: response.status.clone(),
                    created_at: Utc::now().to_rfc3339(),
                    message_count,
                    tokens_used: None,
                };

                if let Err(e) = db.save_session(&record) {
                    eprintln!("⚠️ Failed to save session: {}", e);
                }
            }

            // Update session
            session_manager.update(session_id.clone(), session);

            // Get fresh reference for next iteration
            session = session_manager.get_or_create(session_id.clone());

            // Check status
            if response.status == "complete" {
                println!("✅ Task complete!");
                break;
            } else if response.status == "waiting_for_user" {
                println!("⏸️  Waiting for user...");
                break;
            }
        }

        println!("\n════════════════════════════════════════════════\n");
    }

    Ok(())
}
