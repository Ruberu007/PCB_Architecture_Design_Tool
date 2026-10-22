//! Isolated synthetic Milestone 4 browser fixture; no paid AI calls.
#[path = "support/smoke.rs"]
mod smoke;
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    smoke::run(false).await
}
