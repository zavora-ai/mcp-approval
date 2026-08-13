use std::sync::Arc;

use mcp_approval::{server::ApprovalServer, store::ApprovalStore};
use rmcp::{
    ClientHandler, ClientLifecycleMode, ClientServiceExt, ServiceExt,
    model::{
        CacheScope, CallToolRequestParams, CallToolResponse, ClientCapabilities, ClientInfo,
        Implementation, ProtocolVersion, TaskPayload,
    },
};

#[derive(Clone, Default)]
struct TaskClient;

impl ClientHandler for TaskClient {
    fn get_info(&self) -> ClientInfo {
        ClientInfo::new(
            ClientCapabilities::builder().enable_tasks().build(),
            Implementation::new("approval-conformance", "1"),
        )
        .with_protocol_version(ProtocolVersion::V_2026_07_28)
    }
}

#[tokio::test]
async fn discover_client_receives_and_polls_workflow_task() {
    let (server_transport, client_transport) = tokio::io::duplex(64 * 1024);
    let server_handler = ApprovalServer {
        store: Arc::new(ApprovalStore::new()),
        tasks: rmcp::task_manager::TaskManager::new(),
    };
    let (server, client) = tokio::join!(
        server_handler.serve(server_transport),
        TaskClient.serve_with_lifecycle(
            client_transport,
            ClientLifecycleMode::Discover {
                preferred_versions: vec![ProtocolVersion::V_2026_07_28],
            },
        ),
    );
    let server = server.unwrap();
    let client = client.unwrap();

    let tools = client.list_tools(None).await.unwrap();
    assert_eq!(tools.ttl_ms, Some(3_600_000));
    assert_eq!(tools.cache_scope, Some(CacheScope::Public));

    let response = client
        .call_tool_once(
            CallToolRequestParams::new("intake_and_route").with_arguments(
                serde_json::json!({
                    "domain": "legal",
                    "request_type": "contract_review",
                    "title": "Review supplier agreement",
                    "description": "Conformance task",
                    "requester": "agent",
                    "subject_ref": "contract:test",
                    "priority": "medium",
                    "submit": true
                })
                .as_object()
                .unwrap()
                .clone(),
            ),
        )
        .await
        .unwrap();
    let CallToolResponse::Task(created) = response else {
        panic!("capable client should receive a task handle");
    };
    assert_eq!(created.task.ttl_ms, Some(24 * 60 * 60 * 1000));

    for _ in 0..100 {
        let detailed = client
            .get_task(rmcp::model::GetTaskParams::new(&created.task.task_id))
            .await
            .unwrap();
        if let TaskPayload::Completed { result } = detailed.task.payload {
            assert!(
                serde_json::Value::Object(result)
                    .to_string()
                    .contains("request_id")
            );
            client.cancellation_token().cancel();
            server.cancellation_token().cancel();
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("approval task did not complete");
}
