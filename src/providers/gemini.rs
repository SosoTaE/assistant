use async_trait::async_trait;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use reqwest::Client;
use serde::Deserialize;
use crate::models::{ChatRequest, ChatResponse, Message};
use crate::providers::ai_trait::AiProvider;

pub struct GeminiProvider {
    client: Client,
    api_key: String,
    base_url: String,
}

impl GeminiProvider {
    pub fn new(api_key: String) -> Self {
        let mut headers = HeaderMap::new();

        // Gemini uses a custom header for the API key rather than Bearer auth
        let mut auth_value = HeaderValue::from_str(&api_key)
            .expect("Invalid API Key format");
        auth_value.set_sensitive(true);
        headers.insert("x-goog-api-key", auth_value);
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            api_key,
            base_url: "https://generativelanguage.googleapis.com/v1beta".to_string(),
        }
    }
}

#[async_trait]
impl AiProvider for GeminiProvider {
    async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>> {
        let url = format!("{}/models/{}:generateContent", self.base_url, payload.model);

        let mut contents: Vec<serde_json::Value> = Vec::new();
        let mut system_instruction = String::new();

        for m in payload.messages {
            if m.role == "system" {
                if system_instruction.is_empty() {
                    // 1. The very first system message is Naoko's Master Prompt
                    system_instruction = m.content.clone();
                } else {
                    // 2. Subsequent system messages are Tool Results!
                    // Gemini doesn't allow "system" messages in the conversation array,
                    // so we MUST map tool results to "user" so she can read them chronologically.
                    let gemini_role = "user";

                    if let Some(last_msg) = contents.last_mut() {
                        if last_msg["role"] == gemini_role {
                            let existing = last_msg["parts"][0]["text"].as_str().unwrap_or("");
                            last_msg["parts"][0]["text"] = serde_json::json!(format!("{}\n\n{}", existing, m.content));
                            continue;
                        }
                    }
                    contents.push(serde_json::json!({
                        "role": gemini_role,
                        "parts": [{"text": m.content}]
                    }));
                }
            } else {
                // Map assistant to model, default to user
                let gemini_role = if m.role == "assistant" { "model" } else { "user" };

                // 3. SAFETY NET: Gemini requires STRICT alternating roles.
                // If two of the same role appear sequentially, merge them into a single block.
                if let Some(last_msg) = contents.last_mut() {
                    if last_msg["role"] == gemini_role {
                        let existing = last_msg["parts"][0]["text"].as_str().unwrap_or("");
                        last_msg["parts"][0]["text"] = serde_json::json!(format!("{}\n\n{}", existing, m.content));
                        continue;
                    }
                }

                contents.push(serde_json::json!({
                    "role": gemini_role,
                    "parts": [{"text": m.content}]
                }));
            }
        }

        let mut gemini_payload = serde_json::json!({
            "contents": contents,
        });

        if !system_instruction.is_empty() {
            gemini_payload["systemInstruction"] = serde_json::json!({
                "parts": [{"text": system_instruction}]
            });
        }

        let res = self.client.post(&url)
            .json(&gemini_payload)
            .send().await?;

        if !res.status().is_success() {
            let err = res.text().await?;
            return Err(format!("Gemini API Error: {}", err).into());
        }

        let json_res: serde_json::Value = res.json().await?;

        // Extract the text block safely
        if let Some(text) = json_res["candidates"][0]["content"]["parts"][0]["text"].as_str() {
            Ok(ChatResponse {
                message: Message {
                    role: "assistant".to_string(),
                    content: text.to_string(),
                }
            })
        } else {
            Err("Gemini returned an invalid or empty response structure. It may have hit a safety filter.".into())
        }
    }

    // async fn send_chat(&self, payload: ChatRequest) -> Result<ChatResponse, Box<dyn std::error::Error>> {
    //     // Gemini endpoints include the model name directly in the URL
    //     let url = format!("{}/models/{}:generateContent", self.base_url, payload.model);
    //
    //     // Translate OpenAI-style Message arrays into Gemini's format
    //     let mut contents = Vec::new();
    //     let mut system_instruction = None;
    //
    //     for m in payload.messages {
    //         if m.role == "system" {
    //             // Gemini handles system prompts separately from the main conversation array
    //             system_instruction = Some(serde_json::json!({
    //                 "parts": [{"text": m.content}]
    //             }));
    //         } else {
    //             // Map "assistant" back to "model", otherwise default to "user"
    //             let gemini_role = if m.role == "assistant" { "model" } else { "user" };
    //             contents.push(serde_json::json!({
    //                 "role": gemini_role,
    //                 "parts": [{"text": m.content}]
    //             }));
    //         }
    //     }
    //
    //     let mut gemini_payload = serde_json::json!({
    //         "contents": contents,
    //     });
    //
    //     if let Some(sys) = system_instruction {
    //         gemini_payload["systemInstruction"] = sys;
    //     }
    //
    //     let res = self.client.post(&url)
    //         .json(&gemini_payload)
    //         .send().await?;
    //
    //     // Catch detailed API errors before trying to parse the JSON
    //     if !res.status().is_success() {
    //         let err = res.text().await?;
    //         return Err(format!("Gemini API Error: {}", err).into());
    //     }
    //
    //     let json_res: serde_json::Value = res.json().await?;
    //
    //     // Extract the text block from Gemini's nested response tree
    //     if let Some(text) = json_res["candidates"][0]["content"]["parts"][0]["text"].as_str() {
    //         Ok(ChatResponse {
    //             message: Message {
    //                 role: "assistant".to_string(), // Keep your internal models standardized
    //                 content: text.to_string(),
    //             }
    //         })
    //     } else {
    //         Err("Gemini returned an invalid or empty response structure".into())
    //     }
    // }

    async fn get_embedding(&self, text: String) -> Result<Vec<f32>, anyhow::Error> {
        // text-embedding-004 is Google's latest embedding model
        let model = "text-embedding-004";
        let url = format!("{}/models/{}:embedContent", self.base_url, model);

        let payload = serde_json::json!({
            "model": format!("models/{}", model),
            "content": {
                "parts": [{"text": text}]
            }
        });

        let res = self.client.post(&url)
            .json(&payload)
            .send().await?;

        if !res.status().is_success() {
            let err = res.text().await?;
            return Err(anyhow::anyhow!("Gemini Embedding API Error: {}", err));
        }

        #[derive(Deserialize)]
        struct GeminiEmbedding {
            values: Vec<f32>,
        }
        #[derive(Deserialize)]
        struct GeminiEmbeddingResponse {
            embedding: GeminiEmbedding,
        }

        let json_res: GeminiEmbeddingResponse = res.json().await?;
        Ok(json_res.embedding.values)
    }
}