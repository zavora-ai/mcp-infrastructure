mod client;
mod server;

use client::InfraBackend;
use rmcp::{ServiceExt, transport::stdio};
use server::InfraServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter(tracing_subscriber::EnvFilter::from_default_env()).init();
    let backend = InfraBackend::from_env()?;
    let service = InfraServer { backend }.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
