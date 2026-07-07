use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, Debug)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<Message>,
    pub stream: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Deserialize, Debug)]
pub struct ChatResponse {
    pub message: Message,
}

#[derive(Serialize)]
pub struct EmbedRequest {
    pub model: String,
    pub prompt: String,
}

#[derive(Deserialize, Debug)]
pub struct EmbedResponse {
    pub embedding: Vec<f32>,
}

#[derive(Deserialize, Debug)]
pub struct TriggerPayload {
    pub source: String,
    pub user_id: String,
    pub message: String,
    #[serde(default)]
    pub email: Option<String>,
}

#[derive(Debug)]
pub struct TriggerEvent {
    pub source: String,
    pub user_id: String,
    pub message: String,
    pub email: Option<String>,
}

#[derive(Deserialize, Debug)]
pub struct AiResponse {
    pub user_message: Option<String>,
    pub context_queries: Option<Vec<String>>,
    pub tool_call: Option<Value>,
    pub status: String,
}

#[derive(Serialize, Debug)]
pub struct JobPayload {
    pub name: String,
    pub command: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schedule: Option<Value>,
}

#[derive(Deserialize, Debug)]
pub struct JobResponse {
    pub job: JobInfo,
    pub success: bool,
}

#[derive(Deserialize, Debug)]
pub struct JobInfo {
    #[serde(rename = "ID")]
    pub id: u32,
    pub status: String,
}

#[derive(Deserialize, Debug)]
pub struct HistoryResponse {
    pub success: bool,
    pub data: Vec<ExecutionRecord>,
}

#[derive(Deserialize, Debug)]
pub struct ExecutionRecord {
    #[serde(rename = "ID")]
    pub id: u32,
    pub status: String,
    pub output: String,
    #[serde(rename = "finishedAt")]
    pub finished_at: Option<String>,
}

#[derive(Deserialize, Clone)]
pub struct Tool {
    pub name: String,
    pub executable: String,
    pub tag: String,
    pub description: String,
    pub args: Option<Vec<String>>,
}

