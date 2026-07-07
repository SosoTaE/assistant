use reqwest::Client;
use serde_json::Value;
use crate::models::{JobPayload, HistoryResponse, JobResponse};

pub async fn dispatch_job(
    command: String,
    schedule: Option<Value>,
    api_key: &str,
    scheduler_url: &str,
) -> Result<String, anyhow::Error> {
    let client = Client::new();
    let is_scheduled = schedule.is_some();

    let url = if is_scheduled {
        format!("{}/api/create/job", scheduler_url.trim_end_matches('/'))
    } else {
        format!("{}/api/execute", scheduler_url.trim_end_matches('/'))
    };

    let job_name = format!("AI Task - {}", chrono::Local::now().format("%H:%M:%S"));

    let payload = JobPayload {
        name: job_name.clone(),
        command: command.clone(),
        schedule: schedule.clone(),
    };

    println!("\u{1f680} Sending POST to {}...", url);
    println!("📦 Payload: {}", serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "Error serializing".to_string()));

    let response = client
        .post(&url)
        .header("X-API-Key", api_key)
        .json(&payload)
        .send()
        .await?;

    let status = response.status();

    if [200, 201, 202].contains(&status.as_u16()) {
        let body = response.text().await.unwrap_or_default();
        println!("✅ Job dispatched successfully");

        // Try to parse as JobResponse to extract job ID
        if let Ok(job_response) = serde_json::from_str::<JobResponse>(&body) {
            println!("   Job ID: {}, Status: {}", job_response.job.id, job_response.job.status);
            Ok(job_response.job.id.to_string())
        } else {
            // Fallback: return raw body (might be job ID as plain text)
            Ok(body)
        }
    } else {
        let body = response.text().await.unwrap_or_default();
        let error_msg = format!("Job dispatch failed with status {}. Details: {}", status, body);
        eprintln!("❌ {}", error_msg);
        anyhow::bail!(error_msg)
    }
}

pub async fn get_job_history(
    job_id: u32,
    api_key: &str,
    scheduler_url: &str,
) -> Result<String, anyhow::Error> {
    let client = Client::new();
    let url = format!(
        "{}/api/job/{}/history",
        scheduler_url.trim_end_matches('/'),
        job_id
    );

    println!("\u{1f50d} Fetching execution history for Job ID: {}", job_id);

    let response = client
        .get(&url)
        .header("X-API-Key", api_key)
        .send()
        .await?;

    if !response.status().is_success() {
        let err_body = response.text().await.unwrap_or_default();
        return Ok(format!("ERROR: Could not fetch history. Details: {}", err_body));
    }

    let history: HistoryResponse = response.json().await?;

    if !history.success {
        return Ok("ERROR: Go backend reported failure in the meta response.".to_string());
    }

    if history.data.is_empty() {
        return Ok("STATUS: pending\nOUTPUT:\nJob is still running or has no execution history yet.".to_string());
    }

    let latest_run = &history.data[0];

    // Format result for AI consumption
    let result_string = format!(
        "STATUS: {}\nFINISHED_AT: {}\nOUTPUT:\n{}",
        latest_run.status,
        latest_run.finished_at.as_deref().unwrap_or("unknown"),
        latest_run.output.trim()
    );

    Ok(result_string)
}
