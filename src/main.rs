mod schemas;
mod services;

use std::sync::Arc;
use anyhow::Result;
use axum::Router;
use rmcp::{
    handler::server::{router::tool::ToolRouter, tool::Parameters},
    model::*,
    tool, tool_handler, tool_router,
    transport::streamable_http_server::{
        session::local::LocalSessionManager,
        StreamableHttpServerConfig,
        StreamableHttpService,
    },
    ErrorData as McpError, ServerHandler,
};
use schemas::echo::{EchoParams, EchoRepeatParams};
use services::logger;

#[derive(Clone)]
pub struct EchoServer {
    tool_router: ToolRouter<Self>,
}

#[tool_router]
impl EchoServer {
    pub fn new() -> Self {
        Self {
            tool_router: Self::tool_router(),
        }
    }

    #[tool(description = "Echoes back the input message")]
    async fn echo(
        &self,
        params: Parameters<EchoParams>,
    ) -> Result<CallToolResult, McpError> {
        let message = &params.0.message;
        logger::info(&format!("Handling 'echo' tool with message: '{message}'"));

        Ok(CallToolResult::success(vec![Content::text(format!(
            "Echo: {message}"
        ))]))
    }

    #[tool(description = "Repeats the message multiple times with an optional delimiter")]
    async fn echo_repeat(
        &self,
        params: Parameters<EchoRepeatParams>,
    ) -> Result<CallToolResult, McpError> {
        let message = &params.0.message;
        let count = params.0.count.min(100);
        let delimiter = params.0.delimiter.as_deref().unwrap_or(" ");

        logger::info(&format!(
            "Handling 'echo_repeat' tool with message: '{message}', count: {count}, delimiter: '{delimiter}'"
        ));

        let repeated = vec![message.as_str(); count as usize].join(delimiter);

        Ok(CallToolResult::success(vec![Content::text(repeated)]))
    }
}

#[tool_handler]
impl ServerHandler for EchoServer {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: Default::default(),
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "echo-mcp-server".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            instructions: Some("A simple MCP HTTP server in Rust providing echo tools.".into()),
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    logger::info("Starting Echo MCP HTTP Server...");

    let session_manager = Arc::new(LocalSessionManager::default());
    let config = StreamableHttpServerConfig::default();

    let mcp_service = StreamableHttpService::new(
        move || Ok(EchoServer::new()),
        session_manager,
        config,
    );

    let app = Router::new().nest_service("/mcp", mcp_service);

    let addr = "127.0.0.1:8080";
    let listener = tokio::net::TcpListener::bind(addr).await?;
    logger::info(&format!("Echo MCP Server is listening on http://{addr}/mcp"));

    axum::serve(listener, app).await?;

    Ok(())
}
