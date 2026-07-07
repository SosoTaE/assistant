use async_trait::async_trait;
use crate::models::{ChatRequest, ChatResponse};

#[async_trait]
pub trait AiProvider {
    async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>>;
    async fn get_embedding(&self, text: String) -> Result<Vec<f32>, anyhow::Error>;
}
