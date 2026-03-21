mod rpc;
#[cfg(feature = "wallet")]
mod wallet;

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
    #[cfg(feature = "wallet")]
    pub(crate) wallet: Arc<kaspa_wallet_core::wallet::Wallet>,
    tool_router: ToolRouter<Self>,
}

#[tool_handler]
impl ServerHandler for KaspaMcpServer {
    fn get_info(&self) -> ServerInfo {
        let mut capabilities = ServerCapabilities::default();
        capabilities.tools = Some(ToolsCapability::default());

        #[cfg(not(feature = "wallet"))]
        let instructions = "Kaspa L1 blockchain read-only RPC tools. Query DAG state, balances, blocks, UTXOs, mempool, peers, supply, fees, metrics, headers, and more.";

        #[cfg(feature = "wallet")]
        let instructions = "Kaspa L1 blockchain RPC tools and HD wallet management. Query DAG state, balances, blocks, UTXOs, mempool, peers, supply, fees, metrics, headers, and more. Wallet tools: create/open/close wallets, manage accounts, derive addresses, send transactions.";

        ServerInfo::new(capabilities)
            .with_server_info(Implementation::new("mcp4kas", env!("CARGO_PKG_VERSION")))
            .with_instructions(instructions)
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

    #[allow(unused_mut)]
    let mut router = KaspaMcpServer::rpc_tool_router();
    #[cfg(feature = "wallet")]
    {
        router += KaspaMcpServer::wallet_tool_router();
    }

    #[cfg(feature = "wallet")]
    let wallet = {
        let store = kaspa_wallet_core::wallet::Wallet::local_store()
            .map_err(|e| format!("Failed to create wallet store: {e}"))?;
        let resolver = if url.is_none() {
            Some(Resolver::default())
        } else {
            None
        };
        let w = kaspa_wallet_core::wallet::Wallet::try_with_wrpc(store, resolver, Some(network_id))
            .map_err(|e| format!("Failed to create wallet: {e}"))?;
        let w = Arc::new(w);
        // Connect the wallet's internal RPC client
        if let Some(ref url) = url {
            w.wrpc_client()
                .connect(Some(ConnectOptions {
                    block_async_connect: true,
                    strategy: ConnectStrategy::Fallback,
                    url: Some(url.clone()),
                    ..Default::default()
                }))
                .await
                .map_err(|e| format!("Wallet RPC connect failed: {e}"))?;
        } else {
            w.wrpc_client()
                .connect(Some(ConnectOptions {
                    block_async_connect: true,
                    strategy: ConnectStrategy::Fallback,
                    ..Default::default()
                }))
                .await
                .map_err(|e| format!("Wallet RPC connect failed: {e}"))?;
        }
        eprintln!("mcp4kas: wallet runtime initialized");
        w
    };

    let server = KaspaMcpServer {
        client: Arc::new(client),
        #[cfg(feature = "wallet")]
        wallet,
        tool_router: router,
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
            Some(NetworkId::new(
                kaspa_wrpc_client::prelude::NetworkType::Mainnet,
            )),
            None,
        )
        .expect("client construction should not fail");

        #[allow(unused_mut)]
        let mut router = KaspaMcpServer::rpc_tool_router();
        #[cfg(feature = "wallet")]
        {
            router += KaspaMcpServer::wallet_tool_router();
        }

        KaspaMcpServer {
            client: Arc::new(client),
            #[cfg(feature = "wallet")]
            wallet: {
                let store = kaspa_wallet_core::wallet::Wallet::resident_store()
                    .expect("resident store should not fail");
                Arc::new(
                    kaspa_wallet_core::wallet::Wallet::try_new(store, None, None)
                        .expect("wallet construction should not fail"),
                )
            },
            tool_router: router,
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
            "get_block_template",
            "get_virtual_chain_from_block_v2",
            "convert_sompi",
        ];

        for name in &expected {
            assert!(tool_names.contains(name), "missing tool: {name}");
        }
        assert_eq!(tools.len(), expected.len(), "unexpected tool count");
    }

    #[cfg(feature = "wallet")]
    #[test]
    fn wallet_tool_router_has_all_tools() {
        let router = KaspaMcpServer::wallet_tool_router();
        let tools = router.list_all();
        let tool_names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();

        let expected = [
            "wallet_create",
            "wallet_open",
            "wallet_close",
            "wallet_status",
            "wallet_list",
            "wallet_export_mnemonic",
            "wallet_import",
            "wallet_hint",
            "accounts_create",
            "accounts_list",
            "account_balance",
            "account_new_address",
            "account_send",
            "account_estimate",
            "account_import_mnemonic",
            "account_watch_bip32",
            "account_rename",
            "account_details",
            "account_transfer",
            "account_sweep",
            "account_scan",
            "history_list",
            "history_details",
            "history_lookup",
            "message_sign",
            "message_verify",
        ];

        for name in &expected {
            assert!(tool_names.contains(name), "missing wallet tool: {name}");
        }
        assert_eq!(tools.len(), expected.len(), "unexpected wallet tool count");
    }

    #[cfg(feature = "wallet")]
    #[test]
    fn merged_router_has_all_tools() {
        let mut router = KaspaMcpServer::rpc_tool_router();
        router += KaspaMcpServer::wallet_tool_router();
        let tools = router.list_all();
        let rpc_count = KaspaMcpServer::rpc_tool_router().list_all().len();
        let wallet_count = KaspaMcpServer::wallet_tool_router().list_all().len();
        assert_eq!(
            tools.len(),
            rpc_count + wallet_count,
            "merged router should have all RPC + wallet tools"
        );
    }

    #[cfg(feature = "wallet")]
    #[test]
    fn server_info_instructions_mention_wallet() {
        let server = test_server();
        let info = server.get_info();
        let instructions = info.instructions.expect("instructions should be set");
        assert!(instructions.contains("wallet") || instructions.contains("Wallet"));
    }
}
