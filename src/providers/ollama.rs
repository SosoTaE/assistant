use async_trait::async_trait;
use reqwest::Client;
use crate::models::{ChatRequest, ChatResponse, EmbedResponse};
use crate::providers::ai_trait::AiProvider;

pub struct OllamaProvider {
    client: Client,
    base_url: String,
}

impl OllamaProvider {
    pub fn new(client: Client, base_url: String) -> Self {
        if base_url.is_empty() {
            panic!("URL cannot be empty");
        }
        Self { client, base_url }
    }
}

#[async_trait]
impl AiProvider for OllamaProvider {
    async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/api/chat", self.base_url);
        let res = self.client.post(url).json(&payload).send().await?
            .json::<ChatResponse>().await?;
        Ok(res)
    }

    async fn get_embedding(&self, text: String) -> Result<Vec<f32>, anyhow::Error> {
        let url = format!("{}/api/embeddings", self.base_url);
        let payload = serde_json::json!({
            "model": "qwen3-embedding:0.6b",
            "prompt": text,
        });


        let res = self.client.post(url).json(&payload).send().await?
            .json::<EmbedResponse>().await?;

        Ok(res.embedding)
    }
}
