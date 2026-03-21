mod rpc;

use std::sync::Arc;

use rmcp::{
    ServerHandler, ServiceExt,
    handler::server::router::tool::ToolRouter,
    model::{Implementation, ServerCapabilities, ServerInfo, ToolsCapability},
    tool_handler,
    transport::io::stdio,
};

use kaspa_wrpc_client::{
    KaspaRpcClient, Resolver, WrpcEncoding,
    prelude::{ConnectOptions, ConnectStrategy, NetworkId},
};

#[derive(Clone)]
pub struct KaspaMcpServer {
    pub(crate) client: Arc<KaspaRpcClient>,
    tool_router: ToolRouter<Self>,
}

#[tool_handler]
impl ServerHandler for KaspaMcpServer {
    fn get_info(&self) -> ServerInfo {
        let mut capabilities = ServerCapabilities::default();
        capabilities.tools = Some(ToolsCapability::default());

        ServerInfo::new(capabilities)
            .with_server_info(Implementation::new("mcp4kas", env!("CARGO_PKG_VERSION")))
            .with_instructions(
                "Kaspa L1 blockchain read-only RPC tools. Query DAG state, balances, blocks, UTXOs, mempool, peers, supply, fees, metrics, headers, and more.",
            )
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Determine connection mode: direct URL or resolver
    let url = std::env::var("KASPA_WRPC_URL").ok();
    let network_id = std::env::var("KASPA_NETWORK")
        .unwrap_or_else(|_| "mainnet".to_string())
        .parse::<NetworkId>()
        .map_err(|e| format!("Invalid KASPA_NETWORK value: {e}"))?;

    let client = if let Some(ref url) = url {
        KaspaRpcClient::new(
            WrpcEncoding::Borsh,
            Some(url.as_str()),
            None,
            Some(network_id),
            None,
        )?
    } else {
        KaspaRpcClient::new(
            WrpcEncoding::Borsh,
            None,
            Some(Resolver::default()),
            Some(network_id),
            None,
        )?
    };

    let connect_options = ConnectOptions {
        block_async_connect: true,
        strategy: ConnectStrategy::Fallback,
        ..Default::default()
    };

    client.connect(Some(connect_options)).await?;

    eprintln!("mcp4kas: connected to Kaspa node ({})", network_id);

    let server = KaspaMcpServer {
        client: Arc::new(client),
        tool_router: KaspaMcpServer::rpc_tool_router(),
    };

    let client = Arc::clone(&server.client);
    let service = server.serve(stdio()).await?;
    service.waiting().await?;

    client.disconnect().await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_server() -> KaspaMcpServer {
        let client = KaspaRpcClient::new(
            WrpcEncoding::Borsh,
            None,
            Some(Resolver::default()),
            Some(NetworkId::new(kaspa_wrpc_client::prelude::NetworkType::Mainnet)),
            None,
        )
        .expect("client construction should not fail");
        KaspaMcpServer {
            client: Arc::new(client),
            tool_router: KaspaMcpServer::rpc_tool_router(),
        }
    }

    #[test]
    fn server_info_metadata() {
        let server = test_server();
        let info = server.get_info();
        assert_eq!(info.server_info.name, "mcp4kas");
        assert_eq!(info.server_info.version, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn server_info_has_tools_capability() {
        let server = test_server();
        let info = server.get_info();
        assert!(info.capabilities.tools.is_some());
    }

    #[test]
    fn server_info_has_instructions() {
        let server = test_server();
        let info = server.get_info();
        let instructions = info.instructions.expect("instructions should be set");
        assert!(!instructions.is_empty());
        assert!(instructions.contains("Kaspa"));
    }

    #[test]
    fn tool_router_has_all_tools() {
        let router = KaspaMcpServer::rpc_tool_router();
        let tools = router.list_all();
        let tool_names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();

        let expected = [
            "get_block_dag_info",
            "get_balance_by_address",
            "get_balances_by_addresses",
            "get_utxos_by_addresses",
            "get_block",
            "get_blocks",
            "get_block_count",
            "get_server_info",
            "get_sync_status",
            "get_mempool_entries",
            "get_current_network",
            "get_connected_peer_info",
            "get_virtual_chain_from_block",
            "get_coin_supply",
            "ping",
            "get_system_info",
            "get_connections",
            "get_metrics",
            "get_peer_addresses",
            "get_sink",
            "get_mempool_entry",
            "get_subnetwork",
            "get_headers",
            "get_sink_blue_score",
            "get_node_info",
            "estimate_network_hashes_per_second",
            "get_mempool_entries_by_addresses",
            "get_daa_score_timestamp_estimate",
            "get_utxo_return_address",
            "get_fee_estimate",
            "get_fee_estimate_experimental",
            "get_current_block_color",
        ];

        for name in &expected {
            assert!(tool_names.contains(name), "missing tool: {name}");
        }
        assert_eq!(tools.len(), expected.len(), "unexpected tool count");
    }
}
