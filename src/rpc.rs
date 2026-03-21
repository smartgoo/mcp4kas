use rmcp::{handler::server::wrapper::Parameters, tool, tool_router};
use schemars::JsonSchema;
use serde::Deserialize;

use kaspa_rpc_core::RpcDataVerbosityLevel;
use kaspa_wrpc_client::prelude::RpcApi;

use crate::KaspaMcpServer;

// Parameter structs for tools that need arguments

#[derive(Deserialize, JsonSchema)]
pub struct GetBalanceByAddressParams {
    #[schemars(description = "Kaspa address to query balance for")]
    pub address: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetBalancesByAddressesParams {
    #[schemars(description = "List of Kaspa addresses to query balances for")]
    pub addresses: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetUtxosByAddressesParams {
    #[schemars(description = "List of Kaspa addresses to query UTXOs for")]
    pub addresses: Vec<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetBlockParams {
    #[schemars(description = "Block hash as hex string")]
    pub hash: String,
    #[schemars(description = "Whether to include transaction data")]
    pub include_transactions: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetBlocksParams {
    #[schemars(description = "Low hash to start from (optional, hex string)")]
    pub low_hash: Option<String>,
    #[schemars(description = "Whether to include block data")]
    pub include_blocks: bool,
    #[schemars(description = "Whether to include transaction data")]
    pub include_transactions: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetMempoolEntriesParams {
    #[schemars(description = "Whether to include orphan pool entries")]
    pub include_orphan_pool: bool,
    #[schemars(description = "Whether to filter transaction pool")]
    pub filter_transaction_pool: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetVirtualChainFromBlockParams {
    #[schemars(description = "Starting block hash as hex string")]
    pub start_hash: String,
    #[schemars(description = "Whether to include accepted transaction IDs")]
    pub include_accepted_transaction_ids: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetConnectionsParams {
    #[schemars(description = "Whether to include profile data")]
    pub include_profile_data: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetMetricsParams {
    #[schemars(description = "Include process metrics")]
    pub process_metrics: bool,
    #[schemars(description = "Include connection metrics")]
    pub connection_metrics: bool,
    #[schemars(description = "Include bandwidth metrics")]
    pub bandwidth_metrics: bool,
    #[schemars(description = "Include consensus metrics")]
    pub consensus_metrics: bool,
    #[schemars(description = "Include storage metrics")]
    pub storage_metrics: bool,
    #[schemars(description = "Include custom metrics")]
    pub custom_metrics: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetMempoolEntryParams {
    #[schemars(description = "Transaction ID as hex string")]
    pub transaction_id: String,
    #[schemars(description = "Whether to include orphan pool")]
    pub include_orphan_pool: bool,
    #[schemars(description = "Whether to filter transaction pool")]
    pub filter_transaction_pool: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetSubnetworkParams {
    #[schemars(description = "Subnetwork ID string")]
    pub subnetwork_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetHeadersParams {
    #[schemars(description = "Starting block hash as hex string")]
    pub start_hash: String,
    #[schemars(description = "Maximum number of headers to return")]
    pub limit: u64,
    #[schemars(description = "Whether to return headers in ascending order")]
    pub is_ascending: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct EstimateNetworkHashesPerSecondParams {
    #[schemars(description = "Window size for the estimate")]
    pub window_size: u32,
    #[schemars(description = "Optional starting block hash as hex string")]
    pub start_hash: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetMempoolEntriesByAddressesParams {
    #[schemars(description = "List of Kaspa addresses")]
    pub addresses: Vec<String>,
    #[schemars(description = "Whether to include orphan pool")]
    pub include_orphan_pool: bool,
    #[schemars(description = "Whether to filter transaction pool")]
    pub filter_transaction_pool: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetDaaScoreTimestampEstimateParams {
    #[schemars(description = "List of DAA scores to convert to timestamps")]
    pub daa_scores: Vec<u64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetUtxoReturnAddressParams {
    #[schemars(description = "Transaction ID as hex string")]
    pub txid: String,
    #[schemars(description = "Accepting block DAA score")]
    pub accepting_block_daa_score: u64,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetFeeEstimateExperimentalParams {
    #[schemars(description = "Whether to include verbose fee estimate data")]
    pub verbose: bool,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetCurrentBlockColorParams {
    #[schemars(description = "Block hash as hex string")]
    pub hash: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetBlockTemplateParams {
    #[schemars(description = "Kaspa address to receive block reward")]
    pub pay_address: String,
    #[schemars(
        description = "Extra data as hex string (decoded to bytes, can be omitted for empty)"
    )]
    pub extra_data: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct GetVirtualChainFromBlockV2Params {
    #[schemars(description = "Starting block hash as hex string")]
    pub start_hash: String,
    #[schemars(description = "Data verbosity level: 0=None, 1=Low, 2=High, 3=Full (optional)")]
    pub data_verbosity_level: Option<i32>,
    #[schemars(description = "Minimum confirmation count filter (optional)")]
    pub min_confirmation_count: Option<u64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ConvertSompiParams {
    #[schemars(
        description = "Amount in sompi (smallest unit, 1 KAS = 100,000,000 sompi). Provide this OR kas, not both."
    )]
    pub sompi: Option<u64>,
    #[schemars(
        description = "Amount in KAS (decimal string, e.g. \"1.5\"). Provide this OR sompi, not both."
    )]
    pub kas: Option<String>,
}

const SOMPI_PER_KASPA: u64 = 100_000_000;
const MAX_ADDRESSES: usize = 100;
const MAX_DAA_SCORES: usize = 100;

pub(crate) fn validate_address_count(count: usize) -> Result<(), String> {
    if count > MAX_ADDRESSES {
        return Err(format!("Too many addresses: {count} (max {MAX_ADDRESSES})"));
    }
    Ok(())
}

pub(crate) fn parse_hash(hex: &str) -> Result<kaspa_rpc_core::RpcHash, String> {
    hex.parse().map_err(|e| format!("Invalid hash: {e}"))
}

pub(crate) fn parse_address(addr: &str) -> Result<kaspa_rpc_core::RpcAddress, String> {
    kaspa_rpc_core::RpcAddress::try_from(addr).map_err(|e| format!("Invalid address: {e}"))
}

fn parse_hex_bytes(hex: &str) -> Result<Vec<u8>, String> {
    if hex.len() % 2 != 0 {
        return Err("Hex string must have even length".into());
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|e| format!("Invalid hex: {e}")))
        .collect()
}

fn parse_verbosity_level(level: i32) -> Result<RpcDataVerbosityLevel, String> {
    match level {
        0 => Ok(RpcDataVerbosityLevel::None),
        1 => Ok(RpcDataVerbosityLevel::Low),
        2 => Ok(RpcDataVerbosityLevel::High),
        3 => Ok(RpcDataVerbosityLevel::Full),
        _ => Err(format!(
            "Invalid verbosity level: {level} (valid: 0=None, 1=Low, 2=High, 3=Full)"
        )),
    }
}

#[tool_router(router = rpc_tool_router, vis = "pub")]
impl KaspaMcpServer {
    #[tool(description = "Get DAG state info including tip hashes, difficulty, and network stats")]
    async fn get_block_dag_info(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_block_dag_info()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get balance for a single Kaspa address (requires node with --utxoindex)")]
    async fn get_balance_by_address(
        &self,
        Parameters(params): Parameters<GetBalanceByAddressParams>,
    ) -> Result<String, String> {
        let address = parse_address(&params.address)?;
        let balance = self
            .client
            .get_balance_by_address(address)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"balance": balance}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get balances for multiple Kaspa addresses (max 100)")]
    async fn get_balances_by_addresses(
        &self,
        Parameters(params): Parameters<GetBalancesByAddressesParams>,
    ) -> Result<String, String> {
        validate_address_count(params.addresses.len())?;
        let addresses: Vec<_> = params
            .addresses
            .iter()
            .map(|a| parse_address(a))
            .collect::<Result<_, _>>()?;
        let entries = self
            .client
            .get_balances_by_addresses(addresses)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get UTXOs for given Kaspa addresses (requires node with --utxoindex, max 100 addresses)"
    )]
    async fn get_utxos_by_addresses(
        &self,
        Parameters(params): Parameters<GetUtxosByAddressesParams>,
    ) -> Result<String, String> {
        validate_address_count(params.addresses.len())?;
        let addresses: Vec<_> = params
            .addresses
            .iter()
            .map(|a| parse_address(a))
            .collect::<Result<_, _>>()?;
        let entries = self
            .client
            .get_utxos_by_addresses(addresses)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
    }

    #[tool(description = "Get block data by hash")]
    async fn get_block(
        &self,
        Parameters(params): Parameters<GetBlockParams>,
    ) -> Result<String, String> {
        let hash = parse_hash(&params.hash)?;
        let block = self
            .client
            .get_block(hash, params.include_transactions)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&block).map_err(|e| e.to_string())
    }

    #[tool(description = "Fetch multiple blocks starting from a low hash")]
    async fn get_blocks(
        &self,
        Parameters(params): Parameters<GetBlocksParams>,
    ) -> Result<String, String> {
        let low_hash = params.low_hash.as_deref().map(parse_hash).transpose()?;
        let resp = self
            .client
            .get_blocks(low_hash, params.include_blocks, params.include_transactions)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get current block count (header count and block count)")]
    async fn get_block_count(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_block_count()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get connected node server info (version, network, sync status)")]
    async fn get_server_info(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_server_info()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get node sync status")]
    async fn get_sync_status(&self) -> Result<String, String> {
        let is_synced = self
            .client
            .get_sync_status()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"is_synced": is_synced}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get mempool entries")]
    async fn get_mempool_entries(
        &self,
        Parameters(params): Parameters<GetMempoolEntriesParams>,
    ) -> Result<String, String> {
        let entries = self
            .client
            .get_mempool_entries(params.include_orphan_pool, params.filter_transaction_pool)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
    }

    #[tool(description = "Get the active network (mainnet/testnet)")]
    async fn get_current_network(&self) -> Result<String, String> {
        let network = self
            .client
            .get_current_network()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"network": network.to_string()}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get connected peer details")]
    async fn get_connected_peer_info(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_connected_peer_info()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get virtual chain from a specific block hash")]
    async fn get_virtual_chain_from_block(
        &self,
        Parameters(params): Parameters<GetVirtualChainFromBlockParams>,
    ) -> Result<String, String> {
        let hash = parse_hash(&params.start_hash)?;
        let resp = self
            .client
            // None = no end hash filter; returns the full virtual chain from start_hash
            .get_virtual_chain_from_block(hash, params.include_accepted_transaction_ids, None)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get circulating and max coin supply")]
    async fn get_coin_supply(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_coin_supply()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Ping the connected Kaspa node")]
    async fn ping(&self) -> Result<String, String> {
        self.client.ping().await.map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"status": "ok"}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get system info (CPU count, version, memory)")]
    async fn get_system_info(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_system_info()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get connection count and optional profile data")]
    async fn get_connections(
        &self,
        Parameters(params): Parameters<GetConnectionsParams>,
    ) -> Result<String, String> {
        let resp = self
            .client
            .get_connections(params.include_profile_data)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get node metrics (process, connection, bandwidth, consensus, storage, custom)"
    )]
    async fn get_metrics(
        &self,
        Parameters(params): Parameters<GetMetricsParams>,
    ) -> Result<String, String> {
        let resp = self
            .client
            .get_metrics(
                params.process_metrics,
                params.connection_metrics,
                params.bandwidth_metrics,
                params.consensus_metrics,
                params.storage_metrics,
                params.custom_metrics,
            )
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get known peer addresses in the current network")]
    async fn get_peer_addresses(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_peer_addresses()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get the current virtual's selected parent (sink) hash")]
    async fn get_sink(&self) -> Result<String, String> {
        let resp = self.client.get_sink().await.map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get a single mempool entry by transaction ID")]
    async fn get_mempool_entry(
        &self,
        Parameters(params): Parameters<GetMempoolEntryParams>,
    ) -> Result<String, String> {
        let tx_id = parse_hash(&params.transaction_id)?;
        let entry = self
            .client
            .get_mempool_entry(
                tx_id,
                params.include_orphan_pool,
                params.filter_transaction_pool,
            )
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())
    }

    #[tool(description = "Get subnetwork info by subnetwork ID")]
    async fn get_subnetwork(
        &self,
        Parameters(params): Parameters<GetSubnetworkParams>,
    ) -> Result<String, String> {
        let subnetwork_id = params
            .subnetwork_id
            .parse()
            .map_err(|_| format!("Invalid subnetwork ID: {}", params.subnetwork_id))?;
        let resp = self
            .client
            .get_subnetwork(subnetwork_id)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get block headers starting from a given hash")]
    async fn get_headers(
        &self,
        Parameters(params): Parameters<GetHeadersParams>,
    ) -> Result<String, String> {
        let hash = parse_hash(&params.start_hash)?;
        let resp = self
            .client
            .get_headers(hash, params.limit, params.is_ascending)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get the blue score of the virtual's selected parent (sink)")]
    async fn get_sink_blue_score(&self) -> Result<String, String> {
        let score = self
            .client
            .get_sink_blue_score()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"blue_score": score}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get general node info (p2p ID, mempool size, server version, etc.)")]
    async fn get_node_info(&self) -> Result<String, String> {
        // Fully-qualified to disambiguate from ServerHandler::get_info
        let resp = RpcApi::get_info(&*self.client)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Estimate network hashes per second")]
    async fn estimate_network_hashes_per_second(
        &self,
        Parameters(params): Parameters<EstimateNetworkHashesPerSecondParams>,
    ) -> Result<String, String> {
        let start_hash = params.start_hash.as_deref().map(parse_hash).transpose()?;
        let hashes = self
            .client
            .estimate_network_hashes_per_second(params.window_size, start_hash)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"hashes_per_second": hashes}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get mempool entries filtered by addresses (max 100)")]
    async fn get_mempool_entries_by_addresses(
        &self,
        Parameters(params): Parameters<GetMempoolEntriesByAddressesParams>,
    ) -> Result<String, String> {
        validate_address_count(params.addresses.len())?;
        let addresses: Vec<_> = params
            .addresses
            .iter()
            .map(|a| parse_address(a))
            .collect::<Result<_, _>>()?;
        let entries = self
            .client
            .get_mempool_entries_by_addresses(
                addresses,
                params.include_orphan_pool,
                params.filter_transaction_pool,
            )
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&entries).map_err(|e| e.to_string())
    }

    #[tool(description = "Convert DAA scores to estimated timestamps (max 100 scores)")]
    async fn get_daa_score_timestamp_estimate(
        &self,
        Parameters(params): Parameters<GetDaaScoreTimestampEstimateParams>,
    ) -> Result<String, String> {
        if params.daa_scores.len() > MAX_DAA_SCORES {
            return Err(format!(
                "Too many DAA scores: {} (max {MAX_DAA_SCORES})",
                params.daa_scores.len()
            ));
        }
        let timestamps = self
            .client
            .get_daa_score_timestamp_estimate(params.daa_scores)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&timestamps).map_err(|e| e.to_string())
    }

    #[tool(description = "Get the UTXO return address for a transaction")]
    async fn get_utxo_return_address(
        &self,
        Parameters(params): Parameters<GetUtxoReturnAddressParams>,
    ) -> Result<String, String> {
        let txid = parse_hash(&params.txid)?;
        let address = self
            .client
            .get_utxo_return_address(txid, params.accepting_block_daa_score)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({"return_address": address.to_string()}))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get current fee estimate")]
    async fn get_fee_estimate(&self) -> Result<String, String> {
        let resp = self
            .client
            .get_fee_estimate()
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get experimental fee estimate with optional verbose data")]
    async fn get_fee_estimate_experimental(
        &self,
        Parameters(params): Parameters<GetFeeEstimateExperimentalParams>,
    ) -> Result<String, String> {
        let resp = self
            .client
            .get_fee_estimate_experimental(params.verbose)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(description = "Get block color (blue/red) for a given block hash")]
    async fn get_current_block_color(
        &self,
        Parameters(params): Parameters<GetCurrentBlockColorParams>,
    ) -> Result<String, String> {
        let hash = parse_hash(&params.hash)?;
        let resp = self
            .client
            .get_current_block_color(hash)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get a block template for mining. Returns a raw block to solve and submit."
    )]
    async fn get_block_template(
        &self,
        Parameters(params): Parameters<GetBlockTemplateParams>,
    ) -> Result<String, String> {
        let pay_address = parse_address(&params.pay_address)?;
        let extra_data = match params.extra_data.as_deref() {
            Some(hex) if !hex.is_empty() => parse_hex_bytes(hex)?,
            _ => vec![],
        };
        let resp = self
            .client
            .get_block_template(pay_address, extra_data)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get virtual chain from a block with v2 data verbosity control and confirmation filtering"
    )]
    async fn get_virtual_chain_from_block_v2(
        &self,
        Parameters(params): Parameters<GetVirtualChainFromBlockV2Params>,
    ) -> Result<String, String> {
        let hash = parse_hash(&params.start_hash)?;
        let verbosity = params
            .data_verbosity_level
            .map(parse_verbosity_level)
            .transpose()?;
        let resp = self
            .client
            .get_virtual_chain_from_block_v2(hash, verbosity, params.min_confirmation_count)
            .await
            .map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&resp).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Convert between sompi and KAS. Provide either a sompi amount or a KAS amount. 1 KAS = 100,000,000 sompi."
    )]
    async fn convert_sompi(
        &self,
        Parameters(params): Parameters<ConvertSompiParams>,
    ) -> Result<String, String> {
        match (params.sompi, params.kas.as_deref()) {
            (Some(sompi), None) => {
                let kas_whole = sompi / SOMPI_PER_KASPA;
                let kas_frac = sompi % SOMPI_PER_KASPA;
                let kas_str = format!("{kas_whole}.{kas_frac:08}");
                serde_json::to_string_pretty(&serde_json::json!({
                    "sompi": sompi,
                    "kas": kas_str,
                }))
                .map_err(|e| e.to_string())
            }
            (None, Some(kas_str)) => {
                let kas: f64 = kas_str
                    .parse()
                    .map_err(|_| format!("Invalid KAS amount: {kas_str}"))?;
                if kas < 0.0 {
                    return Err("KAS amount cannot be negative".to_string());
                }
                let sompi = (kas * SOMPI_PER_KASPA as f64).round() as u64;
                let kas_whole = sompi / SOMPI_PER_KASPA;
                let kas_frac = sompi % SOMPI_PER_KASPA;
                let kas_canonical = format!("{kas_whole}.{kas_frac:08}");
                serde_json::to_string_pretty(&serde_json::json!({
                    "sompi": sompi,
                    "kas": kas_canonical,
                }))
                .map_err(|e| e.to_string())
            }
            (Some(_), Some(_)) => Err("Provide either 'sompi' or 'kas', not both".to_string()),
            (None, None) => Err("Provide either 'sompi' or 'kas'".to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- validate_address_count --

    #[test]
    fn validate_address_count_zero() {
        assert!(validate_address_count(0).is_ok());
    }

    #[test]
    fn validate_address_count_one() {
        assert!(validate_address_count(1).is_ok());
    }

    #[test]
    fn validate_address_count_at_limit() {
        assert!(validate_address_count(MAX_ADDRESSES).is_ok());
    }

    #[test]
    fn validate_address_count_over_limit() {
        let err = validate_address_count(MAX_ADDRESSES + 1).unwrap_err();
        assert!(err.contains("Too many addresses"));
        assert!(err.contains(&(MAX_ADDRESSES + 1).to_string()));
    }

    // -- parse_hash --

    #[test]
    fn parse_hash_valid() {
        let hex = "a".repeat(64);
        assert!(parse_hash(&hex).is_ok());
    }

    #[test]
    fn parse_hash_empty() {
        assert!(parse_hash("").is_err());
    }

    #[test]
    fn parse_hash_invalid_hex() {
        let bad = "zzzz".to_string() + &"0".repeat(60);
        assert!(parse_hash(&bad).is_err());
    }

    #[test]
    fn parse_hash_wrong_length() {
        assert!(parse_hash("abcdef").is_err());
    }

    #[test]
    fn parse_hash_error_message() {
        let err = parse_hash("not-a-hash").unwrap_err();
        assert!(err.starts_with("Invalid hash:"));
    }

    // -- parse_address --

    #[test]
    fn parse_address_valid_mainnet() {
        let addr = "kaspa:qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqkx9awp4e";
        assert!(parse_address(addr).is_ok());
    }

    #[test]
    fn parse_address_empty() {
        assert!(parse_address("").is_err());
    }

    #[test]
    fn parse_address_invalid() {
        assert!(parse_address("not-an-address").is_err());
    }

    #[test]
    fn parse_address_error_message() {
        let err = parse_address("bad").unwrap_err();
        assert!(err.starts_with("Invalid address:"));
    }

    // -- Parameter deserialization --

    #[test]
    fn deserialize_get_block_params() {
        let json = serde_json::json!({
            "hash": "abc123",
            "include_transactions": true
        });
        let params: GetBlockParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.hash, "abc123");
        assert!(params.include_transactions);
    }

    #[test]
    fn deserialize_get_blocks_params_with_optional() {
        let json = serde_json::json!({
            "include_blocks": true,
            "include_transactions": false
        });
        let params: GetBlocksParams = serde_json::from_value(json).unwrap();
        assert!(params.low_hash.is_none());
        assert!(params.include_blocks);
        assert!(!params.include_transactions);
    }

    #[test]
    fn deserialize_get_blocks_params_with_low_hash() {
        let json = serde_json::json!({
            "low_hash": "deadbeef",
            "include_blocks": false,
            "include_transactions": false
        });
        let params: GetBlocksParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.low_hash.as_deref(), Some("deadbeef"));
    }

    #[test]
    fn deserialize_estimate_network_hashes_params_optional() {
        let json = serde_json::json!({ "window_size": 100 });
        let params: EstimateNetworkHashesPerSecondParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.window_size, 100);
        assert!(params.start_hash.is_none());
    }

    #[test]
    fn deserialize_estimate_network_hashes_params_with_hash() {
        let json = serde_json::json!({ "window_size": 50, "start_hash": "abc" });
        let params: EstimateNetworkHashesPerSecondParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.start_hash.as_deref(), Some("abc"));
    }

    #[test]
    fn deserialize_get_metrics_params() {
        let json = serde_json::json!({
            "process_metrics": true,
            "connection_metrics": false,
            "bandwidth_metrics": true,
            "consensus_metrics": false,
            "storage_metrics": true,
            "custom_metrics": false
        });
        let params: GetMetricsParams = serde_json::from_value(json).unwrap();
        assert!(params.process_metrics);
        assert!(!params.connection_metrics);
        assert!(params.bandwidth_metrics);
        assert!(!params.consensus_metrics);
        assert!(params.storage_metrics);
        assert!(!params.custom_metrics);
    }

    #[test]
    fn deserialize_mempool_entries_by_addresses_params() {
        let json = serde_json::json!({
            "addresses": ["addr1", "addr2"],
            "include_orphan_pool": true,
            "filter_transaction_pool": false
        });
        let params: GetMempoolEntriesByAddressesParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.addresses.len(), 2);
        assert!(params.include_orphan_pool);
        assert!(!params.filter_transaction_pool);
    }

    #[test]
    fn deserialize_missing_required_field_fails() {
        let json = serde_json::json!({ "include_transactions": true });
        assert!(serde_json::from_value::<GetBlockParams>(json).is_err());
    }

    // -- JSON Schema generation --

    fn schema_has_property(schema: &serde_json::Value, prop: &str) -> bool {
        schema["properties"].get(prop).is_some()
    }

    fn schema_property_description(schema: &serde_json::Value, prop: &str) -> Option<String> {
        schema["properties"][prop]["description"]
            .as_str()
            .map(String::from)
    }

    #[test]
    fn schema_get_block_params() {
        let schema = serde_json::to_value(schemars::schema_for!(GetBlockParams)).unwrap();
        assert!(schema_has_property(&schema, "hash"));
        assert!(schema_has_property(&schema, "include_transactions"));
        assert!(
            schema_property_description(&schema, "hash")
                .unwrap()
                .contains("hash")
        );
    }

    #[test]
    fn schema_get_balance_by_address_params() {
        let schema =
            serde_json::to_value(schemars::schema_for!(GetBalanceByAddressParams)).unwrap();
        assert!(schema_has_property(&schema, "address"));
        assert!(
            schema_property_description(&schema, "address")
                .unwrap()
                .contains("address")
        );
    }

    #[test]
    fn schema_get_metrics_params_has_all_fields() {
        let schema = serde_json::to_value(schemars::schema_for!(GetMetricsParams)).unwrap();
        for field in [
            "process_metrics",
            "connection_metrics",
            "bandwidth_metrics",
            "consensus_metrics",
            "storage_metrics",
            "custom_metrics",
        ] {
            assert!(
                schema_has_property(&schema, field),
                "missing field: {field}"
            );
        }
    }

    #[test]
    fn schema_optional_fields_not_required() {
        let schema = serde_json::to_value(schemars::schema_for!(GetBlocksParams)).unwrap();
        let required = schema["required"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            .unwrap_or_default();
        assert!(!required.contains(&"low_hash"));
        assert!(required.contains(&"include_blocks"));
    }

    // -- parse_hex_bytes --

    #[test]
    fn parse_hex_bytes_valid() {
        assert_eq!(
            parse_hex_bytes("deadbeef").unwrap(),
            vec![0xde, 0xad, 0xbe, 0xef]
        );
    }

    #[test]
    fn parse_hex_bytes_empty() {
        assert_eq!(parse_hex_bytes("").unwrap(), Vec::<u8>::new());
    }

    #[test]
    fn parse_hex_bytes_invalid() {
        assert!(parse_hex_bytes("zz").is_err());
    }

    #[test]
    fn parse_hex_bytes_odd_length() {
        let err = parse_hex_bytes("abc").unwrap_err();
        assert!(err.contains("even length"));
    }

    // -- parse_verbosity_level --

    #[test]
    fn parse_verbosity_level_all_valid() {
        use kaspa_rpc_core::RpcDataVerbosityLevel;
        assert!(matches!(
            parse_verbosity_level(0),
            Ok(RpcDataVerbosityLevel::None)
        ));
        assert!(matches!(
            parse_verbosity_level(1),
            Ok(RpcDataVerbosityLevel::Low)
        ));
        assert!(matches!(
            parse_verbosity_level(2),
            Ok(RpcDataVerbosityLevel::High)
        ));
        assert!(matches!(
            parse_verbosity_level(3),
            Ok(RpcDataVerbosityLevel::Full)
        ));
    }

    #[test]
    fn parse_verbosity_level_invalid() {
        assert!(parse_verbosity_level(4).is_err());
        assert!(parse_verbosity_level(-1).is_err());
    }

    // -- New param deserialization --

    #[test]
    fn deserialize_get_block_template_params() {
        let json = serde_json::json!({ "pay_address": "kaspa:abc" });
        let params: GetBlockTemplateParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.pay_address, "kaspa:abc");
        assert!(params.extra_data.is_none());
    }

    #[test]
    fn deserialize_get_block_template_params_with_extra_data() {
        let json = serde_json::json!({ "pay_address": "kaspa:abc", "extra_data": "deadbeef" });
        let params: GetBlockTemplateParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.extra_data.as_deref(), Some("deadbeef"));
    }

    #[test]
    fn deserialize_get_virtual_chain_v2_params() {
        let json = serde_json::json!({ "start_hash": "abc" });
        let params: GetVirtualChainFromBlockV2Params = serde_json::from_value(json).unwrap();
        assert_eq!(params.start_hash, "abc");
        assert!(params.data_verbosity_level.is_none());
        assert!(params.min_confirmation_count.is_none());
    }

    #[test]
    fn deserialize_get_virtual_chain_v2_params_with_options() {
        let json = serde_json::json!({
            "start_hash": "abc",
            "data_verbosity_level": 2,
            "min_confirmation_count": 10
        });
        let params: GetVirtualChainFromBlockV2Params = serde_json::from_value(json).unwrap();
        assert_eq!(params.data_verbosity_level, Some(2));
        assert_eq!(params.min_confirmation_count, Some(10));
    }

    #[test]
    fn deserialize_convert_sompi_params_sompi() {
        let json = serde_json::json!({ "sompi": 100000000 });
        let params: ConvertSompiParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.sompi, Some(100_000_000));
        assert!(params.kas.is_none());
    }

    #[test]
    fn deserialize_convert_sompi_params_kas() {
        let json = serde_json::json!({ "kas": "1.5" });
        let params: ConvertSompiParams = serde_json::from_value(json).unwrap();
        assert!(params.sompi.is_none());
        assert_eq!(params.kas.as_deref(), Some("1.5"));
    }

    // -- New schema tests --

    #[test]
    fn schema_get_block_template_params() {
        let schema = serde_json::to_value(schemars::schema_for!(GetBlockTemplateParams)).unwrap();
        assert!(schema_has_property(&schema, "pay_address"));
        assert!(schema_has_property(&schema, "extra_data"));
    }

    #[test]
    fn schema_convert_sompi_params() {
        let schema = serde_json::to_value(schemars::schema_for!(ConvertSompiParams)).unwrap();
        assert!(schema_has_property(&schema, "sompi"));
        assert!(schema_has_property(&schema, "kas"));
    }
}
