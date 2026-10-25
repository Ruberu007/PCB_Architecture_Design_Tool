use pcb_server::{AppState, app, config, store::ProjectStore};
use std::{
    net::{Ipv4Addr, SocketAddr},
    path::PathBuf,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "pcb_server=info,tower_http=info".into()),
        )
        .init();
    let database_url = std::env::var("PCB_DATABASE_URL")
        .unwrap_or_else(|_| "sqlite://data/pcb-architect.db".into());
    if std::env::var_os("PCB_DATABASE_URL").is_none() {
        std::fs::create_dir_all("data")?;
    }
    let state = AppState::new(
        ProjectStore::connect(&database_url)
            .await
            .map_err(|_| "Could not initialize database")?,
    );
    if let Some(path) = std::env::var_os("PCB_CONFIG") {
        let settings = config::load(&PathBuf::from(path))?;
        if let Some(ai) = settings.ai {
            state
                .configure(ai, std::env::var("PCB_AI_API_KEY").unwrap_or_default())
                .await
                .map_err(
                    |_| "Invalid AI configuration; check provider, model, base URL and credentials",
                )?;
        }
    }
    let port = std::env::var("PCB_PORT")
        .unwrap_or_else(|_| "3030".into())
        .parse::<u16>()?;
    let listener =
        tokio::net::TcpListener::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port))).await?;
    tracing::info!(address = %listener.local_addr()?, "PCB Architect AI Milestone 12 development server started");
    axum::serve(listener, app(state))
        .with_graceful_shutdown(shutdown())
        .await?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        let mut terminate =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
                .expect("Could not install shutdown handler");
        tokio::select! { _ = tokio::signal::ctrl_c() => {}, _ = terminate.recv() => {} }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Shutting down");
}
