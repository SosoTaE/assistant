use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use reqwest::Client;
use crate::models::{ChatRequest, ChatResponse, Message};
use crate::providers::ai_trait::AiProvider;

pub struct ClaudeProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl ClaudeProvider {
    pub fn new(api_key: String) -> Self {
        let mut headers = HeaderMap::new();

        // Claude strictly requires these specific headers
        let mut auth_value = HeaderValue::from_str(&api_key)
            .expect("Invalid API Key format");
        auth_value.set_sensitive(true);
        headers.insert("x-api-key", auth_value);
        headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            base_url: "https://api.anthropic.com/v1".to_string(),
        }
    }
}

#[async_trait]
impl AiProvider for ClaudeProvider {
    async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/messages", self.base_url);

        let mut messages: Vec<serde_json::Value> = Vec::new();
        let mut system_prompt = String::new();

        for m in payload.messages {
            if m.role == "system" {
                if !system_prompt.is_empty() {
                    system_prompt.push_str("\n");
                }
                system_prompt.push_str(&m.content);
            } else {
                let claude_role = if m.role == "assistant" { "assistant" } else { "user" };

                // SAFETY NET 1: Claude requires STRICT alternating roles.
                // If two of the same role appear sequentially, we must merge them into a single block.
                if let Some(last_msg) = messages.last_mut() {
                    if last_msg["role"] == claude_role {
                        let existing_content = last_msg["content"].as_str().unwrap_or("");
                        last_msg["content"] = serde_json::json!(format!("{}\n\n{}", existing_content, m.content));
                        continue;
                    }
                }

                messages.push(serde_json::json!({
                    "role": claude_role,
                    "content": m.content
                }));
            }
        }

        // SAFETY NET 2: The conversation MUST end with a user message.
        // If the naoko_core engine left a hanging assistant prefill, we safely pop it off.
        if let Some(last) = messages.last() {
            if last["role"] == "assistant" {
                let _prefill = messages.pop().unwrap();
                println!("🧹 Sanitized array: Removed trailing assistant message to satisfy Claude API.");

                // Edge case: If popping that message left the array completely empty, insert a fallback
                if messages.is_empty() {
                    messages.push(serde_json::json!({
                        "role": "user",
                        "content": "Please continue."
                    }));
                }
            }
        }

        let mut claude_payload = serde_json::json!({
            "model": payload.model,
            "max_tokens": 4096,
            "messages": messages,
        });

        if !system_prompt.is_empty() {
            claude_payload["system"] = serde_json::json!(system_prompt);
        }

        let res = self.client.post(&url)
            .json(&claude_payload)
            .send().await?;

        if !res.status().is_success() {
            let err = res.text().await?;
            return Err(format!("Claude API Error: {}", err).into());
        }

        let json_res: serde_json::Value = res.json().await?;

        if let Some(text) = json_res["content"][0]["text"].as_str() {
            Ok(ChatResponse {
                message: Message {
                    role: "assistant".to_string(),
                    content: text.to_string(),
                }
            })
        } else {
            Err("Claude returned an invalid or empty response structure".into())
        }
    }

    async fn get_embedding(&self, _text: String) -> Result<Vec<f32>, anyhow::Error> {
        Err(anyhow::anyhow!("Anthropic Claude does not support native embeddings."))
    }
}