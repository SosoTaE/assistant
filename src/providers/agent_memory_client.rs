use serde::{Deserialize, Serialize};
use reqwest::{Client, RequestBuilder};
use serde_json::{json, Value};
use std::sync::Arc;
use anyhow::{Context, Result};

/// Agent Memory API client — full feature surface of the agent_memory service.
///
/// Auth: if the AGENT_MEMORY_TOKEN env var is set, every request carries
/// `Authorization: Bearer <token>` (the token selects the business server-side).
/// The customer/user partition is always sent via `X-User-Id`.
#[derive(Clone)]
pub struct AgentMemoryClient {
    client: Arc<Client>,
    base_url: String,
    default_user_id: String,
    auth_token: Option<String>,
}

/// Memory node returned from agent_memory
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryNode {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub source: Option<String>,  // "user" or "assistant" (null in API)
    #[serde(alias = "similarity", alias = "score")]
    pub score: f32,  // API uses "score" not "similarity"
    pub frequency: usize,
    #[serde(alias = "connections")]
    pub connections: usize,  // API returns number, not Vec<String>
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub connection_reason: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub via_association: Option<bool>,
}

/// Store request payload
#[derive(Debug, Serialize)]
struct StoreRequest {
    texts: Vec<String>,
}

/// Store response
#[derive(Debug, Deserialize)]
struct StoreResponse {
    stored: Vec<String>,
}

/// Query response
#[derive(Debug, Deserialize)]
struct QueryResponse {
    #[serde(alias = "memories")]
    matches: Vec<MemoryNode>,
}

/// Reflection response
#[derive(Debug, Deserialize)]
struct ReflectionResponse {
    created: usize,
    #[allow(dead_code)]
    links: Vec<Value>,
    #[allow(dead_code)]
    threshold: f32,
}

/// Deduplication response
#[derive(Debug, Deserialize)]
struct DedupResponse {
    merged: usize,
    #[allow(dead_code)]
    merges: Vec<Value>,
    #[allow(dead_code)]
    threshold: f32,
}

impl AgentMemoryClient {
    /// Create a new agent memory client
    pub fn new(base_url: String, default_user_id: String) -> Self {
        Self {
            client: Arc::new(Client::new()),
            base_url: base_url.trim_end_matches('/').to_string(),
            default_user_id,
            auth_token: std::env::var("AGENT_MEMORY_TOKEN").ok(),
        }
    }

    fn user(&self, user_id: Option<String>) -> String {
        user_id.unwrap_or_else(|| self.default_user_id.clone())
    }

    /// Attach X-User-Id + optional bearer token to a request
    fn with_auth(&self, builder: RequestBuilder, user: String) -> RequestBuilder {
        let builder = builder.header("X-User-Id", user);
        match &self.auth_token {
            Some(token) => builder.bearer_auth(token),
            None => builder,
        }
    }

    /// POST helper returning the raw JSON value
    async fn post_json(&self, path: &str, body: Value, user_id: Option<String>) -> Result<Value> {
        let response = self
            .with_auth(
                self.client.post(format!("{}{}", self.base_url, path)),
                self.user(user_id),
            )
            .json(&body)
            .send()
            .await
            .with_context(|| format!("Failed to send request to {}", path))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("{} failed with status {}: {}", path, status, error_text);
        }

        response
            .json()
            .await
            .with_context(|| format!("Failed to parse response from {}", path))
    }

    /// GET helper returning the raw JSON value
    async fn get_json(&self, path_and_query: &str, user_id: Option<String>) -> Result<Value> {
        let response = self
            .with_auth(
                self.client.get(format!("{}{}", self.base_url, path_and_query)),
                self.user(user_id),
            )
            .send()
            .await
            .with_context(|| format!("Failed to send request to {}", path_and_query))?;

        if !response.status().is_success() {
            let status = response.status();
            let error_text = response.text().await.unwrap_or_default();
            anyhow::bail!("{} failed with status {}: {}", path_and_query, status, error_text);
        }

        response
            .json()
            .await
            .with_context(|| format!("Failed to parse response from {}", path_and_query))
    }

    // ─────────────────────────── Core: store / query / list ───────────────────────────

    /// Store a co-occurring batch of memories (batched texts get auto-linked)
    ///
    /// # Example
    /// ```ignore
    /// client.store(
    ///     vec![
    ///         "user: my name is Soso".to_string(),
    ///         "bot: nice to meet you, Soso".to_string(),
    ///     ],
    ///     None,
    /// ).await?;
    /// ```
    pub async fn store(&self, batch: Vec<String>, user_id: Option<String>) -> Result<(usize, Vec<String>)> {
        let value = self
            .post_json(
                "/api/store",
                serde_json::to_value(StoreRequest { texts: batch })?,
                user_id,
            )
            .await?;

        let result: StoreResponse =
            serde_json::from_value(value).context("Failed to parse store response")?;

        let count = result.stored.len();
        Ok((count, result.stored))
    }

    /// Query memories with associative retrieval
    ///
    /// # Example
    /// ```ignore
    /// let memories = client.query(
    ///     "what is my name",
    ///     2,  // 2 hops
    ///     None,
    ///     None,
    /// ).await?;
    /// ```
    pub async fn query(
        &self,
        query: &str,
        association_depth: usize,
        source_filter: Option<&str>,
        user_id: Option<String>,
    ) -> Result<Vec<MemoryNode>> {
        let mut url = format!(
            "/api/query?q={}&association_depth={}",
            urlencoding::encode(query),
            association_depth
        );

        if let Some(source) = source_filter {
            url.push_str(&format!("&source={}", source));
        }

        let value = self.get_json(&url, user_id).await?;

        let result: QueryResponse =
            serde_json::from_value(value).context("Failed to parse query response")?;

        Ok(result.matches)
    }

    /// List all memories for a user
    pub async fn list(&self, user_id: Option<String>) -> Result<Vec<MemoryNode>> {
        let value = self.get_json("/api/list", user_id).await?;

        let result: QueryResponse =
            serde_json::from_value(value).context("Failed to parse list response")?;

        Ok(result.matches)
    }

    /// Full graph for the user: `{ nodes, edges }`
    pub async fn graph(&self, user_id: Option<String>) -> Result<Value> {
        self.get_json("/api/graph", user_id).await
    }

    // ─────────────────────────── Connections ───────────────────────────

    /// Manually connect two memories
    pub async fn connect(
        &self,
        source: &str,
        target: &str,
        reason: Option<&str>,
        user_id: Option<String>,
    ) -> Result<()> {
        let mut payload = json!({ "source": source, "target": target });
        if let Some(r) = reason {
            payload["reason"] = json!(r);
        }
        self.post_json("/api/connect", payload, user_id).await?;
        Ok(())
    }

    /// Remove a link between two memories
    pub async fn disconnect(&self, source: &str, target: &str, user_id: Option<String>) -> Result<()> {
        self.post_json(
            "/api/disconnect",
            json!({ "source": source, "target": target }),
            user_id,
        )
        .await?;
        Ok(())
    }

    /// Remove every connection (keeps the nodes)
    pub async fn disconnect_all(&self, user_id: Option<String>) -> Result<()> {
        self.post_json("/api/disconnect_all", json!({}), user_id).await?;
        Ok(())
    }

    /// Candidate links to review: GET /api/suggest
    pub async fn suggest(
        &self,
        threshold: Option<f32>,
        limit: Option<usize>,
        user_id: Option<String>,
    ) -> Result<Value> {
        let mut url = String::from("/api/suggest?");
        if let Some(t) = threshold {
            url.push_str(&format!("threshold={}&", t));
        }
        if let Some(l) = limit {
            url.push_str(&format!("limit={}&", l));
        }
        self.get_json(url.trim_end_matches(['?', '&']), user_id).await
    }

    // ─────────────────────────── Consolidation / self-organization ───────────────────────────

    /// Autonomous reflection — auto-link similar memories without LLM.
    /// Returns number of new connections created.
    pub async fn reflect(&self, threshold: f32, user_id: Option<String>) -> Result<usize> {
        let value = self
            .post_json("/api/reflect", json!({ "threshold": threshold }), user_id)
            .await?;

        let result: ReflectionResponse =
            serde_json::from_value(value).context("Failed to parse reflect response")?;

        Ok(result.created)
    }

    /// AI-powered reflection — LLM decides which memories to link.
    /// Returns number of new connections created.
    pub async fn reflect_ai(
        &self,
        threshold: f32,
        limit: usize,
        user_id: Option<String>,
    ) -> Result<usize> {
        let value = self
            .post_json(
                "/api/reflect_ai",
                json!({ "threshold": threshold, "limit": limit }),
                user_id,
            )
            .await?;

        let result: ReflectionResponse =
            serde_json::from_value(value).context("Failed to parse reflect_ai response")?;

        Ok(result.created)
    }

    /// Semantic deduplication — merge redundant memories.
    /// `use_ai`: let the LLM confirm merges (service default is AI-confirmed).
    /// Returns number of memories merged.
    pub async fn deduplicate(
        &self,
        threshold: f32,
        use_ai: bool,
        user_id: Option<String>,
    ) -> Result<usize> {
        let value = self
            .post_json(
                "/api/dedup",
                json!({ "threshold": threshold, "ai": use_ai }),
                user_id,
            )
            .await?;

        let result: DedupResponse =
            serde_json::from_value(value).context("Failed to parse dedup response")?;

        Ok(result.merged)
    }

    /// LLM designs the whole memory network (needs LLM features server-side;
    /// degrades to a no-op otherwise).
    pub async fn organize(&self, user_id: Option<String>) -> Result<Value> {
        self.post_json("/api/organize", json!({}), user_id).await
    }

    /// Repeat organize until the network is connected (bounded by max_iterations)
    pub async fn organize_all(&self, max_iterations: Option<usize>, user_id: Option<String>) -> Result<Value> {
        let mut body = json!({});
        if let Some(m) = max_iterations {
            body["max_iterations"] = json!(m);
        }
        self.post_json("/api/organize_all", body, user_id).await
    }

    /// Retire beliefs a newer fact supersedes (LLM feature; safe no-op without key)
    pub async fn revise(&self, threshold: Option<f32>, user_id: Option<String>) -> Result<Value> {
        let mut body = json!({});
        if let Some(t) = threshold {
            body["threshold"] = json!(t);
        }
        self.post_json("/api/revise", body, user_id).await
    }

    // ─────────────────────────── Retention: pin / forget ───────────────────────────

    /// Protect (pinned=true) or unprotect (pinned=false) a memory from forgetting
    pub async fn pin(&self, id: &str, pinned: bool, user_id: Option<String>) -> Result<()> {
        self.post_json("/api/pin", json!({ "id": id, "pinned": pinned }), user_id)
            .await?;
        Ok(())
    }

    /// Evict weak memories. `apply=false` previews what would fade;
    /// `apply=true` actually deletes.
    pub async fn forget(
        &self,
        threshold: Option<f32>,
        apply: bool,
        user_id: Option<String>,
    ) -> Result<Value> {
        let mut body = json!({ "apply": apply });
        if let Some(t) = threshold {
            body["threshold"] = json!(t);
        }
        self.post_json("/api/forget", body, user_id).await
    }

    // ─────────────────────────── Topics ───────────────────────────

    /// Assign a topic to untagged memories (LLM feature)
    pub async fn retag(&self, user_id: Option<String>) -> Result<Value> {
        self.post_json("/api/retag", json!({}), user_id).await
    }

    /// Manually set (or clear, with remove=true) one memory's topic
    pub async fn tag(&self, id: &str, topic: &str, remove: bool, user_id: Option<String>) -> Result<()> {
        self.post_json(
            "/api/tag",
            json!({ "id": id, "topic": topic, "remove": remove }),
            user_id,
        )
        .await?;
        Ok(())
    }

    // ─────────────────────────── Backup ───────────────────────────

    /// Export all memories to JSON
    pub async fn export(&self, user_id: Option<String>) -> Result<Value> {
        self.get_json("/api/export", user_id).await
    }

    /// Import memories from JSON (`reembed=true` if the embedder changed)
    pub async fn import(&self, data: Value, reembed: bool, user_id: Option<String>) -> Result<Value> {
        self.post_json(&format!("/api/import?reembed={}", reembed), data, user_id)
            .await
    }

    /// Health check — agent_memory has no /health endpoint, so probe the root
    pub async fn health(&self) -> Result<bool> {
        let response = self
            .client
            .get(self.base_url.clone())
            .send()
            .await
            .context("Failed to send health check")?;

        Ok(response.status().is_success())
    }
}

/// Convert MemoryNode to NAOKO history format
impl MemoryNode {
    pub fn to_history_string(&self) -> String {
        let source_name = match &self.source {
            Some(s) if s == "user" => "user",
            _ => "naoko"
        };

        let timestamp = self.created_at.as_deref().unwrap_or("unknown");

        format!(
            "<{source} timestamp=\"{timestamp}\" score=\"{score}\" frequency=\"{frequency}\">{text}</{source}>",
            source = source_name,
            timestamp = timestamp,
            score = self.score,
            frequency = self.frequency,
            text = self.text
        )
    }
}

/// Helper: Format memories as conversation history
pub fn format_memories_as_history(memories: &[MemoryNode]) -> String {
    let mut history = String::from("<conversations>\n");

    for memory in memories {
        history.push_str(&memory.to_history_string());
        history.push('\n');
    }

    history.push_str("</conversations>");
    history
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Run only when agent_memory server is running
    async fn test_store_and_query() {
        let client = AgentMemoryClient::new(
            "http://localhost:8081".to_string(),
            "test_user".to_string(),
        );

        // Store
        let batch = vec![
            "user: my name is test".to_string(),
            "bot: nice to meet you, test".to_string(),
        ];

        let (stored, ids) = client.store(batch, None).await.unwrap();
        assert_eq!(stored, 2);
        assert_eq!(ids.len(), 2);

        // Query
        let memories = client.query("my name", 2, None, None).await.unwrap();
        assert!(!memories.is_empty());
        assert!(memories[0].text.contains("test"));
    }

    #[tokio::test]
    #[ignore]
    async fn test_reflection() {
        let client = AgentMemoryClient::new(
            "http://localhost:8081".to_string(),
            "test_user".to_string(),
        );

        let linked = client.reflect(0.7, None).await.unwrap();
        println!("Linked: {}", linked);
    }
}
