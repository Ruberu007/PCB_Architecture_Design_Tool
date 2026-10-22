#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use pcb_server::{AppState, app, config, store::ProjectStore};
use tauri::Manager;

fn main() {
    tracing_subscriber::fmt().init();
    tauri::Builder::default()
        .setup(|application| {
            let directory = application.path().app_data_dir()?;
            std::fs::create_dir_all(&directory)?;
            let database = format!("sqlite://{}", directory.join("projects.db").display());
            tauri::async_runtime::block_on(async {
                // Reserve the port before opening the window. Fail visibly on a collision.
                let listener = tokio::net::TcpListener::bind("127.0.0.1:3030").await?;
                let state = AppState::new(ProjectStore::connect(&database).await?);
                if let Some(path) = std::env::var_os("PCB_CONFIG") {
                    let settings = config::load(std::path::Path::new(&path))?;
                    if let Some(ai) = settings.ai {
                        state
                            .configure(ai, std::env::var("PCB_AI_API_KEY").unwrap_or_default())
                            .await
                            .map_err(|_| "Invalid AI configuration")?;
                    }
                }
                tauri::async_runtime::spawn(async move {
                    if axum::serve(listener, app(state)).await.is_err() {
                        tracing::error!("Local API server stopped unexpectedly");
                    }
                });
                Ok::<(), Box<dyn std::error::Error>>(())
            })?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Could not start PCB Architect AI; check that port 3030 is free");
}
