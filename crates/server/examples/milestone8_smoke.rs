//! Reopens only disposable milestone7_smoke projects; never supplies component facts.
use pcb_server::{AppState, app, store::ProjectStore};
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path=std::env::var("PCB_SELECTION_SMOKE_DATABASE").map_err(|_|"Set PCB_SELECTION_SMOKE_DATABASE to the printed /private/tmp/pcb-m7-smoke-*.db fixture from milestone7_smoke")?;
    if !path.starts_with("/private/tmp/pcb-m7-smoke-")
        || !path.ends_with(".db")
        || !std::path::Path::new(&path).is_file()
    {
        return Err("Only an existing disposable milestone7_smoke database is supported".into());
    }
    let store = ProjectStore::connect(&format!("sqlite://{path}")).await?;
    let projects = store.list().await?;
    if projects.is_empty()
        || projects
            .iter()
            .any(|p| !p.name.contains("SYNTHETIC SOFTWARE TEST"))
    {
        return Err("Refusing non-fixture projects".into());
    }
    println!(
        "SYNTHETIC SOFTWARE TEST ONLY: reusing actual retrieved candidates from {path}; no facts or selections seeded"
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3138").await?;
    axum::serve(listener, app(AppState::new(store))).await?;
    Ok(())
}
