use std::sync::Arc;

use rmcp::{handler::server::wrapper::Parameters, tool, tool_router};

use kaspa_utils::hex::{FromHex, ToHex};
use kaspa_wallet_core::account::{Account, BIP32_ACCOUNT_KIND, LEGACY_ACCOUNT_KIND};
use kaspa_wallet_core::prelude::*;
use kaspa_wallet_core::storage::Binding;
use kaspa_wallet_core::storage::keydata::PrvKeyDataVariantKind;

use super::params::*;
use crate::KaspaMcpServer;

fn parse_account_id(hex: &str) -> Result<AccountId, String> {
    AccountId::from_hex(hex).map_err(|e| format!("Invalid account ID: {e}"))
}

fn parse_account_kind(kind: Option<&str>) -> Result<AccountKind, String> {
    match kind {
        None | Some("bip32") => Ok(BIP32_ACCOUNT_KIND.into()),
        Some("legacy") => Ok(LEGACY_ACCOUNT_KIND.into()),
        Some(other) => Err(format!(
            "Invalid account kind: '{other}'. Must be 'bip32' or 'legacy'."
        )),
    }
}

fn build_payment_destination(address: Address, amount: u64) -> PaymentDestination {
    PaymentDestination::PaymentOutputs(PaymentOutputs {
        outputs: vec![PaymentOutput { address, amount }],
    })
}

// Helper methods for wallet tools (not exposed as MCP tools)
impl KaspaMcpServer {
    fn ensure_wallet_open(&self) -> Result<(), String> {
        if !self.wallet.is_open() {
            return Err("Wallet is not open. Call wallet_open first.".into());
        }
        Ok(())
    }

    async fn get_account(&self, account_id: &AccountId) -> Result<Arc<dyn Account>, String> {
        let guard = self.wallet.guard();
        let guard = guard.lock().await;
        self.wallet
            .clone()
            .get_account_by_id(account_id, &guard)
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Account not found".to_string())
    }
}

#[tool_router(router = wallet_tool_router, vis = "pub")]
impl KaspaMcpServer {
    #[tool(
        description = "Create a new encrypted wallet file with a default BIP-32 account. Returns wallet descriptor (not the mnemonic — use wallet_export_mnemonic for that)."
    )]
    async fn wallet_create(
        &self,
        Parameters(params): Parameters<WalletCreateParams>,
    ) -> Result<String, String> {
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();

        let wallet_args = WalletCreateArgs::new(
            params.title,
            params.filename,
            EncryptionKind::XChaCha20Poly1305,
            None,
            false,
        );

        let (wallet_descriptor, _storage_descriptor) = wallet
            .create_wallet(&secret, wallet_args)
            .await
            .map_err(|e| e.to_string())?;

        // Generate a random mnemonic and store it as private key data
        let mnemonic =
            Mnemonic::random(WordCount::Words24, Language::default()).map_err(|e| e.to_string())?;
        let mnemonic_secret: Secret = mnemonic.phrase().into();

        let prv_key_data_args =
            PrvKeyDataCreateArgs::new(None, None, mnemonic_secret, PrvKeyDataVariantKind::Mnemonic);
        let prv_key_data_id = wallet
            .create_prv_key_data(&secret, prv_key_data_args)
            .await
            .map_err(|e| e.to_string())?;

        // Create a default BIP-32 account
        let account_args = AccountCreateArgs::new_bip32(prv_key_data_id, None, None, None);
        let guard = wallet.guard();
        let guard = guard.lock().await;
        let account = wallet
            .create_account(&secret, account_args, true, &guard)
            .await
            .map_err(|e| e.to_string())?;

        // Start wallet runtime so the wallet is immediately usable
        wallet.start().await.map_err(|e| e.to_string())?;
        wallet
            .activate_accounts(None, &guard)
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "wallet_title": wallet_descriptor.title,
            "wallet_filename": wallet_descriptor.filename,
            "account_id": account.id().to_hex(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
            "note": "Wallet created with default account. Use wallet_export_mnemonic to back up your seed phrase."
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(description = "Open an existing encrypted wallet file and start the wallet runtime")]
    async fn wallet_open(
        &self,
        Parameters(params): Parameters<WalletOpenParams>,
    ) -> Result<String, String> {
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();

        let args = WalletOpenArgs {
            account_descriptors: true,
            legacy_accounts: false,
        };

        let guard = wallet.guard();
        let guard = guard.lock().await;

        let descriptors = wallet
            .open(&secret, params.filename, args, &guard)
            .await
            .map_err(|e| e.to_string())?;

        // Start the wallet runtime (UTXO processor, etc.)
        wallet.start().await.map_err(|e| e.to_string())?;

        // Activate all accounts
        wallet
            .activate_accounts(None, &guard)
            .await
            .map_err(|e| e.to_string())?;

        let account_count = descriptors.as_ref().map(|d| d.len()).unwrap_or(0);

        serde_json::to_string_pretty(&serde_json::json!({
            "status": "open",
            "accounts": account_count,
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(description = "Close the currently open wallet")]
    async fn wallet_close(&self) -> Result<String, String> {
        self.ensure_wallet_open()?;
        self.wallet.close().await.map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&serde_json::json!({ "status": "closed" }))
            .map_err(|e| e.to_string())
    }

    #[tool(description = "Get current wallet status (open/closed, account count)")]
    async fn wallet_status(&self) -> Result<String, String> {
        let wallet = &self.wallet;
        let is_open = wallet.is_open();

        let mut status = serde_json::json!({
            "is_open": is_open,
        });

        if is_open {
            let guard = wallet.guard();
            let guard = guard.lock().await;
            if let Ok(descriptors) = self.wallet.clone().account_descriptors(&guard).await {
                status["account_count"] = serde_json::json!(descriptors.len());
            }
        }

        serde_json::to_string_pretty(&status).map_err(|e| e.to_string())
    }

    #[tool(description = "List available wallet files on disk")]
    async fn wallet_list(&self) -> Result<String, String> {
        let store = self.wallet.store();
        let wallets = store.wallet_list().await.map_err(|e| e.to_string())?;

        let list: Vec<_> = wallets
            .iter()
            .map(|w| {
                serde_json::json!({
                    "title": w.title,
                    "filename": w.filename,
                })
            })
            .collect();

        serde_json::to_string_pretty(&serde_json::json!({ "wallets": list }))
            .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Export the wallet's BIP-39 mnemonic (seed phrase) for backup. Requires the wallet to be open. Optionally specify prv_key_data_id to export a specific key (defaults to first)."
    )]
    async fn wallet_export_mnemonic(
        &self,
        Parameters(params): Parameters<WalletExportMnemonicParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let secret: Secret = params.wallet_secret.into();

        let prv_key_data_list = self
            .wallet
            .clone()
            .prv_key_data_enumerate()
            .await
            .map_err(|e| e.to_string())?;

        let info = if let Some(ref target_id) = params.prv_key_data_id {
            let target = PrvKeyDataId::from_hex(target_id)
                .map_err(|e| format!("Invalid prv_key_data_id: {e}"))?;
            prv_key_data_list
                .iter()
                .find(|i| i.id == target)
                .ok_or_else(|| {
                    let available: Vec<String> =
                        prv_key_data_list.iter().map(|i| i.id.to_hex()).collect();
                    format!(
                        "Private key data '{}' not found. Available: {:?}",
                        target_id, available
                    )
                })?
        } else {
            prv_key_data_list
                .first()
                .ok_or("No private key data found in wallet")?
        };

        let prv_key_data = self
            .wallet
            .get_prv_key_data(&secret, &info.id)
            .await
            .map_err(|e| e.to_string())?
            .ok_or("Private key data not found")?;

        let mnemonic = prv_key_data
            .as_mnemonic(None)
            .map_err(|e| e.to_string())?
            .ok_or("No mnemonic available for this key data")?;

        serde_json::to_string_pretty(&serde_json::json!({
            "mnemonic": mnemonic.phrase(),
            "prv_key_data_id": info.id.to_hex(),
            "warning": "Store this seed phrase securely. Anyone with access to it can control your funds."
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(description = "Create a new BIP-32 HD account in the open wallet")]
    async fn accounts_create(
        &self,
        Parameters(params): Parameters<AccountsCreateParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();

        let prv_key_data_list = self
            .wallet
            .clone()
            .prv_key_data_enumerate()
            .await
            .map_err(|e| e.to_string())?;

        let info = prv_key_data_list
            .first()
            .ok_or("No private key data found. Create a wallet first.")?;

        let account_args = AccountCreateArgs::new_bip32(info.id, None, params.account_name, None);

        let guard = wallet.guard();
        let guard = guard.lock().await;

        let account = wallet
            .create_account(&secret, account_args, true, &guard)
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "account_id": account.id().to_hex(),
            "account_name": account.name(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(description = "List all accounts in the open wallet")]
    async fn accounts_list(&self) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let guard = self.wallet.guard();
        let guard = guard.lock().await;

        let descriptors = self
            .wallet
            .clone()
            .account_descriptors(&guard)
            .await
            .map_err(|e| e.to_string())?;

        let accounts: Vec<_> = descriptors
            .iter()
            .map(|d| {
                let balance = d.balance.as_ref().map(|b| {
                    serde_json::json!({
                        "mature": b.mature,
                        "pending": b.pending,
                    })
                });
                serde_json::json!({
                    "account_id": d.account_id.to_hex(),
                    "account_name": d.account_name,
                    "kind": d.kind.to_string(),
                    "balance": balance,
                    "receive_address": d.receive_address.as_ref().map(|a| a.to_string()),
                })
            })
            .collect();

        serde_json::to_string_pretty(&serde_json::json!({ "accounts": accounts }))
            .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get balance for a specific account (in sompi; 1 KAS = 100,000,000 sompi)"
    )]
    async fn account_balance(
        &self,
        Parameters(params): Parameters<AccountBalanceParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let account = self.get_account(&account_id).await?;

        let balance = account.balance();

        match balance {
            Some(b) => serde_json::to_string_pretty(&serde_json::json!({
                "mature": b.mature,
                "pending": b.pending,
                "outgoing": b.outgoing,
                "mature_utxo_count": b.mature_utxo_count,
                "pending_utxo_count": b.pending_utxo_count,
            }))
            .map_err(|e| e.to_string()),
            None => serde_json::to_string_pretty(&serde_json::json!({
                "mature": 0,
                "pending": 0,
                "note": "Balance not yet available. Ensure the wallet runtime is started (wallet_open)."
            }))
            .map_err(|e| e.to_string()),
        }
    }

    #[tool(
        description = "Derive a new receive address for an account (advances the HD derivation index)"
    )]
    async fn account_new_address(
        &self,
        Parameters(params): Parameters<AccountNewAddressParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let account = self.get_account(&account_id).await?;

        let derivation_capable = account
            .clone()
            .as_derivation_capable()
            .map_err(|e| format!("Account does not support address derivation: {e}"))?;

        let address = derivation_capable
            .new_receive_address()
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "address": address.to_string(),
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(description = "Send KAS from an account. Builds, signs, and submits the transaction.")]
    async fn account_send(
        &self,
        Parameters(params): Parameters<AccountSendParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let secret: Secret = params.wallet_secret.into();
        let destination_address = crate::rpc::parse_address(&params.destination)?;
        let destination = build_payment_destination(destination_address, params.amount_sompi);
        let priority_fee = Fees::SenderPays(params.priority_fee_sompi.unwrap_or(0));

        let account = self.get_account(&account_id).await?;
        let abortable = workflow_core::abortable::Abortable::default();

        let (summary, tx_ids) = account
            .send(
                destination,
                None,
                priority_fee,
                None,
                secret,
                None,
                &abortable,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;

        let tx_id_strings: Vec<String> = tx_ids.iter().map(|id| id.to_string()).collect();

        serde_json::to_string_pretty(&serde_json::json!({
            "transaction_ids": tx_id_strings,
            "aggregate_fees": summary.aggregate_fees,
            "number_of_transactions": summary.number_of_generated_transactions,
            "final_amount": summary.final_transaction_amount,
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Estimate transaction fees without actually sending. Returns fee breakdown."
    )]
    async fn account_estimate(
        &self,
        Parameters(params): Parameters<AccountEstimateParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let destination_address = crate::rpc::parse_address(&params.destination)?;
        let destination = build_payment_destination(destination_address, params.amount_sompi);
        let priority_fee = Fees::SenderPays(params.priority_fee_sompi.unwrap_or(0));

        let account = self.get_account(&account_id).await?;
        let abortable = workflow_core::abortable::Abortable::default();

        let settings = kaspa_wallet_core::tx::generator::GeneratorSettings::try_new_with_account(
            account,
            destination,
            None,
            priority_fee,
            None,
        )
        .map_err(|e| e.to_string())?;

        let generator =
            kaspa_wallet_core::tx::generator::Generator::try_new(settings, None, Some(&abortable))
                .map_err(|e| e.to_string())?;

        // Consume all generated transactions (dry run — no signing/submission)
        use futures_util::StreamExt;
        let mut stream = generator.stream();
        while let Some(result) = stream.next().await {
            let _tx: kaspa_wallet_core::tx::PendingTransaction =
                result.map_err(|e| e.to_string())?;
        }

        let summary = generator.summary();

        serde_json::to_string_pretty(&serde_json::json!({
            "aggregate_fees": summary.aggregate_fees,
            "aggregate_mass": summary.aggregate_mass,
            "number_of_transactions": summary.number_of_generated_transactions,
            "final_amount": summary.final_transaction_amount,
        }))
        .map_err(|e| e.to_string())
    }

    // ── Wallet import / hint ──────────────────────────────────────────

    #[tool(
        description = "Import an existing wallet from a BIP-39 mnemonic. Creates a new wallet file, imports the mnemonic, and starts the wallet runtime."
    )]
    async fn wallet_import(
        &self,
        Parameters(params): Parameters<WalletImportParams>,
    ) -> Result<String, String> {
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();

        let wallet_args = WalletCreateArgs::new(
            params.title,
            params.filename,
            EncryptionKind::XChaCha20Poly1305,
            None,
            false,
        );

        let (wallet_descriptor, _) = wallet
            .create_wallet(&secret, wallet_args)
            .await
            .map_err(|e| e.to_string())?;

        let mnemonic = Mnemonic::new(params.mnemonic.trim(), Language::English)
            .map_err(|e| format!("Invalid mnemonic: {e}"))?;

        let payment_secret: Option<Secret> = params.payment_secret.map(|s| s.into());
        let account_kind = parse_account_kind(params.account_kind.as_deref())?;

        let account = wallet
            .import_with_mnemonic(&secret, payment_secret.as_ref(), mnemonic, account_kind)
            .await
            .map_err(|e| e.to_string())?;

        // Start wallet runtime so the wallet is immediately usable
        wallet.start().await.map_err(|e| e.to_string())?;
        let guard = wallet.guard();
        let guard = guard.lock().await;
        wallet
            .activate_accounts(None, &guard)
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "wallet_title": wallet_descriptor.title,
            "wallet_filename": wallet_descriptor.filename,
            "account_id": account.id().to_hex(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
            "note": "Wallet imported from mnemonic and ready to use."
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Set or remove the wallet phishing hint. The hint is displayed when the wallet is opened to help detect phishing. Omit 'hint' to clear it."
    )]
    async fn wallet_hint(
        &self,
        Parameters(params): Parameters<WalletHintParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let store = self.wallet.store();

        match params.hint {
            None => {
                store.set_user_hint(None).await.map_err(|e| e.to_string())?;
                serde_json::to_string_pretty(&serde_json::json!({
                    "status": "hint removed"
                }))
                .map_err(|e| e.to_string())
            }
            Some(hint) => {
                store
                    .set_user_hint(Some(hint.into()))
                    .await
                    .map_err(|e| e.to_string())?;
                serde_json::to_string_pretty(&serde_json::json!({
                    "status": "hint set"
                }))
                .map_err(|e| e.to_string())
            }
        }
    }

    // ── Account import / watch ────────────────────────────────────────

    #[tool(
        description = "Import an account from a BIP-39 mnemonic into the currently open wallet. Supports 'bip32' (default) and 'legacy' account kinds."
    )]
    async fn account_import_mnemonic(
        &self,
        Parameters(params): Parameters<AccountImportMnemonicParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();
        let payment_secret: Option<Secret> = params.payment_secret.map(|s| s.into());

        let mnemonic = Mnemonic::new(params.mnemonic.trim(), Language::English)
            .map_err(|e| format!("Invalid mnemonic: {e}"))?;

        let account_kind = parse_account_kind(params.account_kind.as_deref())?;

        let account = wallet
            .import_with_mnemonic(&secret, payment_secret.as_ref(), mnemonic, account_kind)
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "account_id": account.id().to_hex(),
            "account_name": account.name(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Create a watch-only BIP-32 account from an extended public key (xpub). No private keys are stored — view-only."
    )]
    async fn account_watch_bip32(
        &self,
        Parameters(params): Parameters<AccountWatchBip32Params>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let wallet = &self.wallet;
        let secret: Secret = params.wallet_secret.into();

        let args = AccountCreateArgsBip32Watch::new(params.account_name, vec![params.xpub_key]);

        let account = wallet
            .create_account_bip32_watch(&secret, args)
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "account_id": account.id().to_hex(),
            "account_name": account.name(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
            "note": "Watch-only account created. No private keys stored."
        }))
        .map_err(|e| e.to_string())
    }

    // ── Account management ────────────────────────────────────────────

    #[tool(
        description = "Rename an account or remove its name. Omit 'name' to remove the current name."
    )]
    async fn account_rename(
        &self,
        Parameters(params): Parameters<AccountRenameParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let secret: Secret = params.wallet_secret.into();

        let account = self.get_account(&account_id).await?;

        account
            .rename(&secret, params.name.as_deref())
            .await
            .map_err(|e| e.to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "account_id": account_id.to_hex(),
            "name": params.name,
            "status": "renamed"
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Get detailed account info including extended public keys (xpub) and receive address."
    )]
    async fn account_details(
        &self,
        Parameters(params): Parameters<AccountDetailsParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let account = self.get_account(&account_id).await?;

        let mut details = serde_json::json!({
            "account_id": account_id.to_hex(),
            "account_name": account.name(),
            "account_kind": account.account_kind().to_string(),
            "receive_address": account.receive_address().map(|a| a.to_string()).ok(),
            "change_address": account.change_address().map(|a| a.to_string()).ok(),
        });

        if let Some(balance) = account.balance() {
            details["balance"] = serde_json::json!({
                "mature": balance.mature,
                "pending": balance.pending,
                "outgoing": balance.outgoing,
            });
        }

        if let Some(xpub_keys) = account.xpub_keys() {
            let xpubs: Vec<String> = xpub_keys.iter().map(|k| k.to_string(None)).collect();
            details["xpub_keys"] = serde_json::json!(xpubs);
        }

        serde_json::to_string_pretty(&details).map_err(|e| e.to_string())
    }

    // ── Transaction tools ─────────────────────────────────────────────

    #[tool(
        description = "Transfer KAS between accounts in the same wallet. Sends from source account to target account's receive address."
    )]
    async fn account_transfer(
        &self,
        Parameters(params): Parameters<AccountTransferParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let target_account_id = parse_account_id(&params.target_account_id)?;
        let secret: Secret = params.wallet_secret.into();

        let account = self.get_account(&account_id).await?;
        let target_account = self.get_account(&target_account_id).await?;

        let target_address = target_account
            .receive_address()
            .map_err(|e| format!("Failed to get target receive address: {e}"))?;

        let destination = build_payment_destination(target_address.clone(), params.amount_sompi);
        let priority_fee = Fees::SenderPays(params.priority_fee_sompi.unwrap_or(0));
        let abortable = workflow_core::abortable::Abortable::default();

        let (summary, tx_ids) = account
            .send(
                destination,
                None,
                priority_fee,
                None,
                secret,
                None,
                &abortable,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;

        let tx_id_strings: Vec<String> = tx_ids.iter().map(|id| id.to_string()).collect();

        serde_json::to_string_pretty(&serde_json::json!({
            "transaction_ids": tx_id_strings,
            "target_address": target_address.to_string(),
            "aggregate_fees": summary.aggregate_fees,
            "number_of_transactions": summary.number_of_generated_transactions,
            "final_amount": summary.final_transaction_amount,
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Sweep (consolidate) all UTXOs in an account by sending all funds to the account's own change address. Reduces UTXO count."
    )]
    async fn account_sweep(
        &self,
        Parameters(params): Parameters<AccountSweepParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let secret: Secret = params.wallet_secret.into();

        let account = self.get_account(&account_id).await?;
        let abortable = workflow_core::abortable::Abortable::default();

        let (summary, tx_ids) = account
            .sweep(secret, None, None, &abortable, None)
            .await
            .map_err(|e| e.to_string())?;

        let tx_id_strings: Vec<String> = tx_ids.iter().map(|id| id.to_string()).collect();

        serde_json::to_string_pretty(&serde_json::json!({
            "transaction_ids": tx_id_strings,
            "aggregate_fees": summary.aggregate_fees,
            "number_of_transactions": summary.number_of_generated_transactions,
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Scan extended address derivation chains for an account. Discovers UTXOs on derived addresses. Useful for recovery or legacy account discovery."
    )]
    async fn account_scan(
        &self,
        Parameters(params): Parameters<AccountScanParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let secret: Secret = params.wallet_secret.into();
        let start = params.start.unwrap_or(0);
        let count = params.count.unwrap_or(100_000);

        let account = self.get_account(&account_id).await?;

        let derivation_capable = account
            .clone()
            .as_derivation_capable()
            .map_err(|e| format!("Account does not support derivation scanning: {e}"))?;

        let abortable = workflow_core::abortable::Abortable::default();

        derivation_capable
            .derivation_scan(
                secret,
                None,
                start,
                start + count,
                128,
                false,
                None,
                &abortable,
                true,
                None,
            )
            .await
            .map_err(|e| e.to_string())?;

        // After scan, get updated balance
        let balance = account.balance();

        let mut result = serde_json::json!({
            "status": "scan complete",
            "range_start": start,
            "range_end": start + count,
        });

        if let Some(b) = balance {
            result["balance"] = serde_json::json!({
                "mature": b.mature,
                "pending": b.pending,
                "mature_utxo_count": b.mature_utxo_count,
                "pending_utxo_count": b.pending_utxo_count,
            });
        }

        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
    }

    // ── Transaction history ───────────────────────────────────────────

    #[tool(
        description = "List recent transaction history for an account. Returns transaction summaries."
    )]
    async fn history_list(
        &self,
        Parameters(params): Parameters<HistoryListParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let limit = params.limit.unwrap_or(25);

        let network_id = self
            .wallet
            .clone()
            .network_id()
            .map_err(|e| e.to_string())?;
        let binding = Binding::Account(account_id);
        let store = self
            .wallet
            .store()
            .as_transaction_record_store()
            .map_err(|e| e.to_string())?;

        let mut ids = store
            .transaction_id_iter(&binding, &network_id)
            .await
            .map_err(|e| e.to_string())?;

        use futures_util::TryStreamExt;
        let mut transactions = Vec::new();
        let mut errors = 0u32;

        while let Some(id) = ids.try_next().await.map_err(|e| e.to_string())? {
            if transactions.len() >= limit {
                break;
            }
            match store.load_single(&binding, &network_id, &id).await {
                Ok(record) => {
                    transactions.push(serde_json::json!({
                        "id": record.id.to_string(),
                        "unixtime_msec": record.unixtime_msec,
                        "value": record.value,
                        "block_daa_score": record.block_daa_score,
                        "note": record.note,
                    }));
                }
                Err(_) => {
                    errors += 1;
                }
            }
        }

        let mut result = serde_json::json!({
            "transactions": transactions,
            "count": transactions.len(),
        });
        if errors > 0 {
            result["load_errors"] = serde_json::json!(errors);
        }

        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
    }

    #[tool(description = "List recent transaction history with full UTXO details for an account.")]
    async fn history_details(
        &self,
        Parameters(params): Parameters<HistoryDetailsParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let limit = params.limit.unwrap_or(25);

        let network_id = self
            .wallet
            .clone()
            .network_id()
            .map_err(|e| e.to_string())?;
        let binding = Binding::Account(account_id);
        let store = self
            .wallet
            .store()
            .as_transaction_record_store()
            .map_err(|e| e.to_string())?;

        let mut ids = store
            .transaction_id_iter(&binding, &network_id)
            .await
            .map_err(|e| e.to_string())?;

        use futures_util::TryStreamExt;
        let mut transactions = Vec::new();
        let mut errors = 0u32;

        while let Some(id) = ids.try_next().await.map_err(|e| e.to_string())? {
            if transactions.len() >= limit {
                break;
            }
            match store.load_single(&binding, &network_id, &id).await {
                Ok(record) => {
                    let record_value = serde_json::to_value(&*record).map_err(|e| e.to_string())?;
                    transactions.push(record_value);
                }
                Err(_) => {
                    errors += 1;
                }
            }
        }

        let mut result = serde_json::json!({
            "transactions": transactions,
            "count": transactions.len(),
        });
        if errors > 0 {
            result["load_errors"] = serde_json::json!(errors);
        }

        serde_json::to_string_pretty(&result).map_err(|e| e.to_string())
    }

    #[tool(
        description = "Look up a specific transaction by ID from the wallet's local transaction store."
    )]
    async fn history_lookup(
        &self,
        Parameters(params): Parameters<HistoryLookupParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        let account_id = parse_account_id(&params.account_id)?;
        let txid = TransactionId::from_hex(params.transaction_id.as_str())
            .map_err(|e| format!("Invalid transaction ID: {e}"))?;

        let network_id = self
            .wallet
            .clone()
            .network_id()
            .map_err(|e| e.to_string())?;
        let binding = Binding::Account(account_id);
        let store = self
            .wallet
            .store()
            .as_transaction_record_store()
            .map_err(|e| e.to_string())?;

        let record = store
            .load_single(&binding, &network_id, &txid)
            .await
            .map_err(|e| e.to_string())?;

        let record_value = serde_json::to_value(&*record).map_err(|e| e.to_string())?;
        serde_json::to_string_pretty(&record_value).map_err(|e| e.to_string())
    }

    // ── Message signing ───────────────────────────────────────────────

    #[tool(
        description = "Sign a message with the private key corresponding to a Kaspa address. Only PubKey addresses are supported. Returns the signature as a hex string."
    )]
    async fn message_sign(
        &self,
        Parameters(params): Parameters<MessageSignParams>,
    ) -> Result<String, String> {
        self.ensure_wallet_open()?;
        use kaspa_wallet_core::message::{PersonalMessage, SignMessageOptions, sign_message};

        let account_id = parse_account_id(&params.account_id)?;
        let secret: Secret = params.wallet_secret.into();
        let kaspa_address = crate::rpc::parse_address(&params.address)?;

        if kaspa_address.version != kaspa_addresses::Version::PubKey {
            return Err("Only PubKey addresses are supported for message signing".into());
        }

        let account = self.get_account(&account_id).await?;
        let keydata = account
            .prv_key_data(secret)
            .await
            .map_err(|e| e.to_string())?;

        let derivation_capable = account
            .clone()
            .as_derivation_capable()
            .map_err(|e| format!("Account does not support key derivation: {e}"))?;

        let (receive, change) = derivation_capable
            .derivation()
            .addresses_indexes(&[&kaspa_address])
            .map_err(|e| e.to_string())?;

        let private_keys = derivation_capable
            .create_private_keys(&keydata, &None, &receive, &change)
            .map_err(|e| e.to_string())?;

        let privkey = private_keys
            .iter()
            .find(|(addr, _)| **addr == kaspa_address)
            .map(|(_, key)| key.secret_bytes())
            .ok_or("Address not found in account derivation paths")?;

        let pm = PersonalMessage(&params.message);
        let options = SignMessageOptions { no_aux_rand: false };
        let signature =
            sign_message(&pm, &privkey, &options).map_err(|e| format!("Signing failed: {e}"))?;

        let sig_hex = kaspa_utils::hex::ToHex::to_hex(&signature.as_slice());

        serde_json::to_string_pretty(&serde_json::json!({
            "signature": sig_hex,
            "address": params.address,
        }))
        .map_err(|e| e.to_string())
    }

    #[tool(
        description = "Verify a message signature against a Kaspa address. Only PubKey addresses are supported. Does not require the wallet to be open."
    )]
    async fn message_verify(
        &self,
        Parameters(params): Parameters<MessageVerifyParams>,
    ) -> Result<String, String> {
        use kaspa_bip32::secp256k1::XOnlyPublicKey;
        use kaspa_wallet_core::message::{PersonalMessage, verify_message};

        let kaspa_address = crate::rpc::parse_address(&params.address)?;

        if kaspa_address.version != kaspa_addresses::Version::PubKey {
            return Err("Only PubKey addresses are supported for message verification".into());
        }

        let pubkey = XOnlyPublicKey::from_slice(&kaspa_address.payload[0..32])
            .map_err(|e| format!("Failed to extract public key from address: {e}"))?;

        let signature_bytes = Vec::<u8>::from_hex(&params.signature)
            .map_err(|e| format!("Invalid hex signature: {e}"))?;

        let pm = PersonalMessage(&params.message);
        verify_message(&pm, &signature_bytes, &pubkey)
            .map_err(|_| "Signature verification failed".to_string())?;

        serde_json::to_string_pretty(&serde_json::json!({
            "verified": true,
            "address": params.address,
        }))
        .map_err(|e| e.to_string())
    }
}
