use std::sync::Arc;
use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Config {
    pub ai: AiConfig,
    pub auth: AuthConfig,
    pub services: ServicesConfig,
    pub engine: EngineConfig,
    pub agent_memory: AgentMemoryConfig,
}

#[derive(Deserialize, Debug, Clone)]
pub struct AiConfig {
    /// One of: "gemini" | "chatgpt" | "openai" | "claude" | "anthropic" | "ollama"
    pub provider: String,
    /// Main model for reasoning and complex tasks
    pub model: String,
    /// Cheaper model for classification (optional, defaults to main model)
    #[serde(default)]
    pub classification_model: Option<String>,
    /// Model for summarization (optional, defaults to main model)
    #[serde(default)]
    pub summarization_model: Option<String>,
    /// Model for planning (optional, defaults to main model)
    #[serde(default)]
    pub planning_model: Option<String>,
}

impl AiConfig {
    /// Get the classification model (falls back to main model if not set)
    pub fn get_classification_model(&self) -> &str {
        self.classification_model.as_deref().unwrap_or(&self.model)
    }

    /// Get the summarization model (falls back to main model if not set)
    pub fn get_summarization_model(&self) -> &str {
        self.summarization_model.as_deref().unwrap_or(&self.model)
    }

    /// Get the planning model (falls back to main model if not set)
    pub fn get_planning_model(&self) -> &str {
        self.planning_model.as_deref().unwrap_or(&self.model)
    }
}

#[derive(Deserialize, Debug, Clone)]
pub struct AuthConfig {
    /// Name of the env var that holds the shared API key (NOT the key itself)
    pub api_key_env: String,
    #[serde(default)]
    pub allowed_user_ids: Vec<String>,
    #[serde(default)]
    pub allowed_sources: Vec<String>,
    #[serde(default)]
    pub allowed_emails: Vec<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct ServicesConfig {
    pub ollama_url: String,
    pub scheduler_url: String,
    /// Name of the env var for job scheduler API key
    #[serde(default = "default_scheduler_api_key_env")]
    pub scheduler_api_key_env: String,
}

fn default_scheduler_api_key_env() -> String {
    "JOB_SCHEDULER_API_KEY".to_string()
}

#[derive(Deserialize, Debug, Clone)]
pub struct AgentMemoryConfig {
    /// Enable agent_memory (if false, falls back to Qdrant)
    #[serde(default = "default_agent_memory_enabled")]
    pub enabled: bool,
    /// Agent Memory API URL
    #[serde(default = "default_agent_memory_url")]
    pub api_url: String,
    /// How many hops to follow in the graph
    #[serde(default = "default_association_depth")]
    pub association_depth: usize,
    /// Enable reflection (auto-linking similar memories)
    #[serde(default = "default_reflection_enabled")]
    pub reflection_enabled: bool,
    /// Similarity threshold for reflection
    #[serde(default = "default_reflection_threshold")]
    pub reflection_threshold: f32,
    /// Enable deduplication
    #[serde(default = "default_dedup_enabled")]
    pub dedup_enabled: bool,
    /// Deduplication threshold
    #[serde(default = "default_dedup_threshold")]
    pub dedup_threshold: f32,
    /// Maintenance interval in hours
    #[serde(default = "default_maintenance_interval_hours")]
    pub maintenance_interval_hours: u64,
    /// Use AI for reflection (costs tokens)
    #[serde(default = "default_use_ai_reflection")]
    pub use_ai_reflection: bool,
}

#[derive(Deserialize, Debug, Clone)]
pub struct EngineConfig {
    pub max_react_loops: u32,
    pub job_poll_retries: u32,
    pub job_poll_interval_secs: u64,
    pub recent_memory_limit: u32,
    // Memory search parameters
    #[serde(default = "default_semantic_search_limit")]
    pub semantic_search_limit: u64,
    #[serde(default = "default_semantic_score_threshold")]
    pub semantic_score_threshold: f32,
    // Session management
    #[serde(default = "default_session_ttl_minutes")]
    pub session_ttl_minutes: u64,
    #[serde(default = "default_max_session_messages")]
    pub max_session_messages: usize,
    // Deduplication
    #[serde(default = "default_enable_deduplication")]
    pub enable_deduplication: bool,
    #[serde(default = "default_deduplication_threshold")]
    pub deduplication_threshold: f32,
    #[serde(default = "default_deduplication_check_limit")]
    pub deduplication_check_limit: u64,
    // Summarization
    #[serde(default = "default_enable_summarization")]
    pub enable_summarization: bool,
    #[serde(default = "default_summarization_threshold")]
    pub summarization_threshold: usize,
    #[serde(default = "default_summarization_model")]
    pub summarization_model: String,
    // Hybrid search
    #[serde(default = "default_enable_hybrid_search")]
    pub enable_hybrid_search: bool,
    #[serde(default = "default_keyword_boost")]
    pub keyword_boost: f32,
    // Planning
    #[serde(default = "default_enable_planning")]
    pub enable_planning: bool,
    #[serde(default = "default_planning_complexity_threshold")]
    pub planning_complexity_threshold: usize,
}

fn default_semantic_search_limit() -> u64 {
    50
}

fn default_semantic_score_threshold() -> f32 {
    0.3
}

fn default_session_ttl_minutes() -> u64 {
    30
}

fn default_max_session_messages() -> usize {
    50
}

fn default_enable_deduplication() -> bool {
    true
}

fn default_deduplication_threshold() -> f32 {
    0.95
}

fn default_deduplication_check_limit() -> u64 {
    20
}

fn default_enable_summarization() -> bool {
    true
}

fn default_summarization_threshold() -> usize {
    30
}

fn default_summarization_model() -> String {
    "claude-haiku-3-5".to_string()
}

fn default_enable_hybrid_search() -> bool {
    true
}

fn default_keyword_boost() -> f32 {
    0.2
}

fn default_enable_planning() -> bool {
    true
}

fn default_planning_complexity_threshold() -> usize {
    20  // Use planning mode if user request is longer than 20 words
}

fn default_agent_memory_enabled() -> bool {
    true
}

fn default_agent_memory_url() -> String {
    "http://localhost:8081".to_string()
}

fn default_association_depth() -> usize {
    2
}

fn default_reflection_enabled() -> bool {
    true
}

fn default_reflection_threshold() -> f32 {
    0.7
}

fn default_dedup_enabled() -> bool {
    true
}

fn default_dedup_threshold() -> f32 {
    0.92
}

fn default_maintenance_interval_hours() -> u64 {
    1
}

fn default_use_ai_reflection() -> bool {
    false
}

impl Config {
    /// Load config.json from disk into an Arc for cheap cloning across tasks.
    pub fn load(path: &str) -> Result<Arc<Self>, Box<dyn std::error::Error>> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read {}: {}", path, e))?;
        let cfg: Config = serde_json::from_str(&raw)
            .map_err(|e| format!("Failed to parse {}: {}", path, e))?;
        Ok(Arc::new(cfg))
    }

    /// OR-semantics allowlist: a request is authorized if its identity appears
    /// in ANY of the configured allowlists. Empty lists deny everyone.
    pub fn is_authorized(&self, source: &str, user_id: &str, email: Option<&str>) -> bool {
        if self.auth.allowed_user_ids.iter().any(|u| u == user_id) {
            return true;
        }
        if self.auth.allowed_sources.iter().any(|s| s == source) {
            return true;
        }
        if let Some(e) = email {
            if self.auth.allowed_emails.iter().any(|x| x == e) {
                return true;
            }
        }
        false
    }
}
