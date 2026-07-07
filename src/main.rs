mod models;
mod providers;
mod tools;
mod jobs;
mod api;
mod engine;
mod config;
mod session;
mod session_db;
mod planner;
mod question_generator;
mod loop_detector;
mod loop_supervisor;
mod json_fixer;

use actix_web::{web, App, HttpServer};
use tokio::sync::mpsc;
use crate::models::TriggerEvent;

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load env (.env) and config (config.json) up front so misconfig fails fast.
    dotenv::dotenv().ok();
    let config = config::Config::load("config.json")?;

    let (tx, rx) = mpsc::channel::<TriggerEvent>(100);
    let tx_data = web::Data::new(tx);
    let cfg_data = web::Data::new(config.clone());

    // Spawn the ReAct engine loop with its own config clone.
    let engine_config = config.clone();
    tokio::spawn(async move {
        let naoko_core = engine::naoko_core_loop(rx, engine_config).await;
        println!("naoko_core exit = {:?}", naoko_core);
    });

    HttpServer::new(move || {
        App::new()
            .app_data(tx_data.clone())
            .app_data(cfg_data.clone())
            .service(api::handle_trigger)
    })
        .bind(("0.0.0.0", 8080))?
        .run()
        .await?;

    Ok(())
}
