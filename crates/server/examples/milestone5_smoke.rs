//! Isolated synthetic Milestone 5 browser fixture with a seeded planning selection, not real engineering evidence.
#[path = "support/smoke.rs"]
mod smoke;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    smoke::run(true).await
}
