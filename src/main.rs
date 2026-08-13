use mcp_approval::server::ApprovalServer;
use mcp_approval::store::ApprovalStore;
use rmcp::{ServiceExt, transport::stdio};
use std::sync::Arc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("info".parse().unwrap()),
        )
        .init();
    let store = Arc::new(ApprovalStore::new());
    let server = ApprovalServer {
        store,
        tasks: rmcp::task_manager::TaskManager::new(),
    };
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
