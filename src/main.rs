use rmcp::{ServiceExt, transport::stdio};
use tracing_subscriber::EnvFilter;
use recognize_mcp_rs::RecognizeServer;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let server = RecognizeServer::new();
    tracing::info!("serving extract_fields over stdio (no network)");
    server.serve(stdio()).await?.waiting().await?;
    Ok(())
}
