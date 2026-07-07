use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use reqwest::Client;
use serde::Deserialize;
use crate::models::{ChatRequest, ChatResponse, Message};
use crate::providers::ai_trait::AiProvider;

pub struct ChatGPTProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl ChatGPTProvider {
    pub fn new(api_key: String) -> Self {
        let mut headers = HeaderMap::new();
        let mut auth_value = HeaderValue::from_str(&format!("Bearer {}", api_key))
            .expect("Invalid API Key format");
        auth_value.set_sensitive(true);
        headers.insert(AUTHORIZATION, auth_value);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            base_url: "https://api.openai.com/v1".to_string(),
        }
    }
}

#[async_trait]
impl AiProvider for ChatGPTProvider {
    async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/chat/completions", self.base_url);

        let openai_payload = serde_json::json!({
            "model": payload.model,
            "messages": payload.messages,
            "stream": payload.stream
        });

        #[derive(Deserialize)]
        struct OpenAIChoice {
            message: Message,
        }
        #[derive(Deserialize)]
        struct OpenAIResponse {
            choices: Vec<OpenAIChoice>,
        }

        let res = self.client.post(url)
            .json(&openai_payload)
            .send().await?
            .json::<OpenAIResponse>().await?;

        if let Some(choice) = res.choices.into_iter().next() {
            Ok(ChatResponse {
                message: choice.message,
            })
        } else {
            Err("OpenAI returned no choices".into())
        }
    }

    async fn get_embedding(&self, text: String) -> Result<Vec<f32>, anyhow::Error> {
        let url = format!("{}/embeddings", self.base_url);

        let payload = serde_json::json!({
            "model": "text-embedding-3-small",
            "input": text
        });

        #[derive(Deserialize)]
        struct EmbeddingData {
            embedding: Vec<f32>,
        }
        #[derive(Deserialize)]
        struct OpenAIEmbeddingResponse {
            data: Vec<EmbeddingData>,
        }

        let res = self.client.post(url)
            .json(&payload)
            .send().await?
            .json::<OpenAIEmbeddingResponse>().await?;

        if let Some(data) = res.data.into_iter().next() {
            Ok(data.embedding)
        } else {
            Err(anyhow::anyhow!("OpenAI returned no embedding data"))
        }
    }
}
