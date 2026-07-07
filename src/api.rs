use std::sync::Arc;
use actix_web::{post, web, HttpRequest, HttpResponse, Responder};
use subtle::ConstantTimeEq;
use tokio::sync::mpsc;
use crate::config::Config;
use crate::models::{TriggerPayload, TriggerEvent};

#[post("/api/trigger")]
pub async fn handle_trigger(
    req: HttpRequest,
    payload: web::Json<TriggerPayload>,
    tx: web::Data<mpsc::Sender<TriggerEvent>>,
    config: web::Data<Arc<Config>>,
) -> impl Responder {

    // 1. API-KEY GATE
    let expected_key = match std::env::var(&config.auth.api_key_env) {
        Ok(k) => k,
        Err(_) => {
            eprintln!(
                "\u{26a0}\u{fe0f} API-key env var '{}' is not set. Rejecting all requests.",
                config.auth.api_key_env
            );
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "status": "error",
                "detail": "Server misconfiguration: API key not set"
            }));
        }
    };

    let provided = req
        .headers()
        .get("X-API-Key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");

    // Constant-time compare; ct_eq returns Choice(1) on equality, Choice(0) otherwise.
    // Differing lengths short-circuit to a deny.
    let key_ok = provided.len() == expected_key.len()
        && bool::from(provided.as_bytes().ct_eq(expected_key.as_bytes()));

    if !key_ok {
        eprintln!("\u{1f6ab} Rejected request: invalid or missing X-API-Key.");
        return HttpResponse::Unauthorized().json(serde_json::json!({
            "status": "error",
            "detail": "Invalid or missing API key"
        }));
    }

    // 2. IDENTITY ALLOWLIST (OR-semantics across user_id / source / email)
    if !config.is_authorized(&payload.source, &payload.user_id, payload.email.as_deref()) {
        eprintln!(
            "\u{1f6ab} Rejected request: identity not allowlisted. source={}, user_id={}, email={:?}",
            payload.source, payload.user_id, payload.email
        );
        return HttpResponse::Forbidden().json(serde_json::json!({
            "status": "error",
            "detail": "Identity not allowlisted"
        }));
    }

    // 3. ENQUEUE
    let event = TriggerEvent {
        source: payload.source.clone(),
        user_id: payload.user_id.clone(),
        message: payload.message.clone(),
        email: payload.email.clone(),
    };

    match tx.send(event).await {
        Ok(_) => HttpResponse::Accepted().json(serde_json::json!({
            "status": "success",
            "detail": "Task handed over to Naoko Core"
        })),
        Err(e) => {
            eprintln!("\u{274c} Failed to send to Core: {}", e);
            HttpResponse::InternalServerError().finish()
        }
    }
}
