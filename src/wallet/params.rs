use schemars::JsonSchema;
use serde::Deserialize;

#[derive(Deserialize, JsonSchema)]
pub struct WalletCreateParams {
    #[schemars(description = "Password to encrypt the wallet file")]
    pub wallet_secret: String,
    #[schemars(description = "Optional wallet title")]
    pub title: Option<String>,
    #[schemars(description = "Optional wallet filename (without extension)")]
    pub filename: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct WalletOpenParams {
    #[schemars(description = "Password to decrypt the wallet file")]
    pub wallet_secret: String,
    #[schemars(
        description = "Optional wallet filename (without extension). Uses default if omitted."
    )]
    pub filename: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct WalletExportMnemonicParams {
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(
        description = "Optional private key data ID (hex). If omitted, exports the first key data. Use accounts_list to see available key data IDs."
    )]
    pub prv_key_data_id: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountsCreateParams {
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "Optional human-readable account name")]
    pub account_name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountBalanceParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountNewAddressParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountSendParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "Destination Kaspa address")]
    pub destination: String,
    #[schemars(description = "Amount to send in sompi (1 KAS = 100_000_000 sompi)")]
    pub amount_sompi: u64,
    #[schemars(description = "Optional priority fee in sompi")]
    pub priority_fee_sompi: Option<u64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountEstimateParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Destination Kaspa address")]
    pub destination: String,
    #[schemars(description = "Amount to send in sompi (1 KAS = 100_000_000 sompi)")]
    pub amount_sompi: u64,
    #[schemars(description = "Optional priority fee in sompi")]
    pub priority_fee_sompi: Option<u64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct WalletImportParams {
    #[schemars(description = "Password to encrypt the wallet file")]
    pub wallet_secret: String,
    #[schemars(description = "BIP-39 mnemonic seed phrase (12 or 24 words)")]
    pub mnemonic: String,
    #[schemars(description = "Optional BIP-39 passphrase (payment secret)")]
    pub payment_secret: Option<String>,
    #[schemars(description = "Account kind: 'bip32' (default) or 'legacy'")]
    pub account_kind: Option<String>,
    #[schemars(description = "Optional wallet title")]
    pub title: Option<String>,
    #[schemars(description = "Optional wallet filename (without extension)")]
    pub filename: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct WalletHintParams {
    #[schemars(
        description = "Phishing hint text to display when opening wallet. Omit to clear the hint."
    )]
    pub hint: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountImportMnemonicParams {
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "BIP-39 mnemonic seed phrase (12 or 24 words)")]
    pub mnemonic: String,
    #[schemars(description = "Optional BIP-39 passphrase (payment secret)")]
    pub payment_secret: Option<String>,
    #[schemars(description = "Account kind: 'bip32' (default) or 'legacy'")]
    pub account_kind: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountWatchBip32Params {
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "Extended public key (xpub) for watch-only account")]
    pub xpub_key: String,
    #[schemars(description = "Optional human-readable account name")]
    pub account_name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountRenameParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "New account name. Omit to remove the name.")]
    pub name: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountDetailsParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountTransferParams {
    #[schemars(description = "Source account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "Target account ID (hex string) to receive funds")]
    pub target_account_id: String,
    #[schemars(description = "Amount to transfer in sompi (1 KAS = 100_000_000 sompi)")]
    pub amount_sompi: u64,
    #[schemars(description = "Optional priority fee in sompi")]
    pub priority_fee_sompi: Option<u64>,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountSweepParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct AccountScanParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(description = "Starting derivation index (default: 0)")]
    pub start: Option<usize>,
    #[schemars(description = "Number of derivations to scan (default: 100000)")]
    pub count: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct HistoryListParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Maximum number of transactions to return (default: 25)")]
    pub limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct HistoryDetailsParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Maximum number of transactions to return (default: 25)")]
    pub limit: Option<usize>,
}

#[derive(Deserialize, JsonSchema)]
pub struct HistoryLookupParams {
    #[schemars(description = "Transaction ID (hex string)")]
    pub transaction_id: String,
    #[schemars(description = "Account ID (hex string) to search within")]
    pub account_id: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct MessageSignParams {
    #[schemars(description = "Account ID (hex string)")]
    pub account_id: String,
    #[schemars(description = "Wallet encryption password")]
    pub wallet_secret: String,
    #[schemars(
        description = "Kaspa address (PubKey type) whose private key will sign the message"
    )]
    pub address: String,
    #[schemars(description = "Message text to sign")]
    pub message: String,
}

#[derive(Deserialize, JsonSchema)]
pub struct MessageVerifyParams {
    #[schemars(description = "Kaspa address (PubKey type) that supposedly signed the message")]
    pub address: String,
    #[schemars(description = "Signature as hex string")]
    pub signature: String,
    #[schemars(description = "Original message text that was signed")]
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- Parameter deserialization --

    #[test]
    fn deserialize_wallet_export_mnemonic_params_minimal() {
        let json = serde_json::json!({ "wallet_secret": "pass" });
        let params: WalletExportMnemonicParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.wallet_secret, "pass");
        assert!(params.prv_key_data_id.is_none());
    }

    #[test]
    fn deserialize_wallet_export_mnemonic_params_with_id() {
        let json = serde_json::json!({ "wallet_secret": "pass", "prv_key_data_id": "abc123" });
        let params: WalletExportMnemonicParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.prv_key_data_id.as_deref(), Some("abc123"));
    }

    #[test]
    fn deserialize_wallet_create_params_minimal() {
        let json = serde_json::json!({ "wallet_secret": "test123" });
        let params: WalletCreateParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.wallet_secret, "test123");
        assert!(params.title.is_none());
        assert!(params.filename.is_none());
    }

    #[test]
    fn deserialize_wallet_create_params_full() {
        let json = serde_json::json!({
            "wallet_secret": "test123",
            "title": "My Wallet",
            "filename": "mywallet"
        });
        let params: WalletCreateParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.title.as_deref(), Some("My Wallet"));
        assert_eq!(params.filename.as_deref(), Some("mywallet"));
    }

    #[test]
    fn deserialize_wallet_open_params() {
        let json = serde_json::json!({
            "wallet_secret": "pass",
            "filename": "mywallet"
        });
        let params: WalletOpenParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.wallet_secret, "pass");
        assert_eq!(params.filename.as_deref(), Some("mywallet"));
    }

    #[test]
    fn deserialize_account_send_params() {
        let json = serde_json::json!({
            "account_id": "abc123",
            "wallet_secret": "pass",
            "destination": "kaspa:qqqq",
            "amount_sompi": 100000000u64,
            "priority_fee_sompi": 1000u64
        });
        let params: AccountSendParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.amount_sompi, 100_000_000);
        assert_eq!(params.priority_fee_sompi, Some(1000));
    }

    #[test]
    fn deserialize_account_send_params_no_fee() {
        let json = serde_json::json!({
            "account_id": "abc123",
            "wallet_secret": "pass",
            "destination": "kaspa:qqqq",
            "amount_sompi": 50000u64
        });
        let params: AccountSendParams = serde_json::from_value(json).unwrap();
        assert!(params.priority_fee_sompi.is_none());
    }

    #[test]
    fn deserialize_account_estimate_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "destination": "kaspa:qqqq",
            "amount_sompi": 200000u64
        });
        let params: AccountEstimateParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.amount_sompi, 200_000);
    }

    #[test]
    fn deserialize_missing_required_fails() {
        let json = serde_json::json!({ "title": "no secret" });
        assert!(serde_json::from_value::<WalletCreateParams>(json).is_err());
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
    fn schema_wallet_create_params() {
        let schema = serde_json::to_value(schemars::schema_for!(WalletCreateParams)).unwrap();
        assert!(schema_has_property(&schema, "wallet_secret"));
        assert!(schema_has_property(&schema, "title"));
        assert!(schema_has_property(&schema, "filename"));
        assert!(
            schema_property_description(&schema, "wallet_secret")
                .unwrap()
                .contains("encrypt")
        );
    }

    #[test]
    fn schema_account_send_params() {
        let schema = serde_json::to_value(schemars::schema_for!(AccountSendParams)).unwrap();
        for field in ["account_id", "wallet_secret", "destination", "amount_sompi"] {
            assert!(schema_has_property(&schema, field), "missing: {field}");
        }
    }

    #[test]
    fn schema_optional_fields_not_required() {
        let schema = serde_json::to_value(schemars::schema_for!(AccountSendParams)).unwrap();
        let required = schema["required"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            .unwrap_or_default();
        assert!(!required.contains(&"priority_fee_sompi"));
        assert!(required.contains(&"destination"));
    }

    // -- New param struct tests --

    #[test]
    fn deserialize_wallet_import_params_minimal() {
        let json = serde_json::json!({
            "wallet_secret": "pass",
            "mnemonic": "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about"
        });
        let params: WalletImportParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.wallet_secret, "pass");
        assert!(params.payment_secret.is_none());
        assert!(params.account_kind.is_none());
    }

    #[test]
    fn deserialize_wallet_import_params_full() {
        let json = serde_json::json!({
            "wallet_secret": "pass",
            "mnemonic": "abandon abandon",
            "payment_secret": "extra",
            "account_kind": "legacy",
            "title": "Imported",
            "filename": "imported_wallet"
        });
        let params: WalletImportParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.account_kind.as_deref(), Some("legacy"));
        assert_eq!(params.title.as_deref(), Some("Imported"));
    }

    #[test]
    fn deserialize_wallet_hint_params() {
        let json = serde_json::json!({ "hint": "my secret hint" });
        let params: WalletHintParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.hint.as_deref(), Some("my secret hint"));

        let json_empty = serde_json::json!({});
        let params_empty: WalletHintParams = serde_json::from_value(json_empty).unwrap();
        assert!(params_empty.hint.is_none());
    }

    #[test]
    fn deserialize_account_import_mnemonic_params() {
        let json = serde_json::json!({
            "wallet_secret": "pass",
            "mnemonic": "abandon abandon",
            "account_kind": "bip32"
        });
        let params: AccountImportMnemonicParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.account_kind.as_deref(), Some("bip32"));
    }

    #[test]
    fn deserialize_account_watch_bip32_params() {
        let json = serde_json::json!({
            "wallet_secret": "pass",
            "xpub_key": "xpub661MyMwAqRbcF...",
            "account_name": "Watch Only"
        });
        let params: AccountWatchBip32Params = serde_json::from_value(json).unwrap();
        assert_eq!(params.xpub_key, "xpub661MyMwAqRbcF...");
        assert_eq!(params.account_name.as_deref(), Some("Watch Only"));
    }

    #[test]
    fn deserialize_account_rename_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "wallet_secret": "pass",
            "name": "New Name"
        });
        let params: AccountRenameParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.name.as_deref(), Some("New Name"));
    }

    #[test]
    fn deserialize_account_transfer_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "wallet_secret": "pass",
            "target_account_id": "def",
            "amount_sompi": 100000000u64
        });
        let params: AccountTransferParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.target_account_id, "def");
        assert_eq!(params.amount_sompi, 100_000_000);
    }

    #[test]
    fn deserialize_account_sweep_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "wallet_secret": "pass"
        });
        let params: AccountSweepParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.account_id, "abc");
    }

    #[test]
    fn deserialize_account_scan_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "wallet_secret": "pass",
            "start": 10,
            "count": 500
        });
        let params: AccountScanParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.start, Some(10));
        assert_eq!(params.count, Some(500));
    }

    #[test]
    fn deserialize_history_list_params() {
        let json = serde_json::json!({ "account_id": "abc", "limit": 50 });
        let params: HistoryListParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.limit, Some(50));
    }

    #[test]
    fn deserialize_history_lookup_params() {
        let json = serde_json::json!({
            "transaction_id": "txid123",
            "account_id": "abc"
        });
        let params: HistoryLookupParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.transaction_id, "txid123");
    }

    #[test]
    fn deserialize_message_sign_params() {
        let json = serde_json::json!({
            "account_id": "abc",
            "wallet_secret": "pass",
            "address": "kaspa:qqqq",
            "message": "Hello Kaspa!"
        });
        let params: MessageSignParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.message, "Hello Kaspa!");
    }

    #[test]
    fn deserialize_message_verify_params() {
        let json = serde_json::json!({
            "address": "kaspa:qqqq",
            "signature": "abcd1234",
            "message": "Hello Kaspa!"
        });
        let params: MessageVerifyParams = serde_json::from_value(json).unwrap();
        assert_eq!(params.signature, "abcd1234");
    }

    #[test]
    fn schema_wallet_import_params() {
        let schema = serde_json::to_value(schemars::schema_for!(WalletImportParams)).unwrap();
        assert!(schema_has_property(&schema, "wallet_secret"));
        assert!(schema_has_property(&schema, "mnemonic"));
        assert!(schema_has_property(&schema, "payment_secret"));
        assert!(schema_has_property(&schema, "account_kind"));
    }

    #[test]
    fn schema_message_sign_params() {
        let schema = serde_json::to_value(schemars::schema_for!(MessageSignParams)).unwrap();
        for field in ["account_id", "wallet_secret", "address", "message"] {
            assert!(schema_has_property(&schema, field), "missing: {field}");
        }
    }

    #[test]
    fn schema_account_transfer_params() {
        let schema = serde_json::to_value(schemars::schema_for!(AccountTransferParams)).unwrap();
        let required = schema["required"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            .unwrap_or_default();
        assert!(required.contains(&"target_account_id"));
        assert!(required.contains(&"amount_sompi"));
        assert!(!required.contains(&"priority_fee_sompi"));
    }
}
