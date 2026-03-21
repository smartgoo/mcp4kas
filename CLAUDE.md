# mcp4kas

Rust MCP (Model Context Protocol) server exposing Kaspa L1 blockchain RPC tools. Runs over stdio transport. Optionally includes HD wallet management (disabled by default).

## Build / Test / Run

```bash
cargo build                    # compile (read-only RPC tools only)
cargo build --features wallet  # compile with wallet management tools
cargo test                     # run tests
cargo test --features wallet   # run tests including wallet tests
cargo run                      # start MCP server (read-only)
cargo run --features wallet    # start MCP server with wallet tools
```

## Features

- **`wallet`** (disabled by default) — Adds 25 HD wallet management tools with near-full kaspa-cli parity: wallet create/open/close/import/hint, account create/import/watch/rename/scan/sweep, send/transfer/estimate, transaction history, message sign/verify. Wallet files are encrypted at rest (XChaCha20-Poly1305 + Argon2). PSKB (multisig) and legacy KDX import are deferred.

## Environment Variables

- `KASPA_WRPC_URL` — direct wRPC endpoint (e.g. `ws://127.0.0.1:17110`). If unset, uses the default public resolver.
- `KASPA_NETWORK` — network ID (default: `mainnet`). Accepts `mainnet`, `testnet-10`, `testnet-11`, etc.

## Architecture

- `src/main.rs` — Server bootstrap: Kaspa wRPC client connection, MCP server setup, stdio transport. Conditionally initializes wallet runtime.
- `src/rpc.rs` — Read-only MCP tool implementations. Each tool maps to a Kaspa RPC call.
- `src/wallet/` — (feature: `wallet`) HD wallet MCP tools, conditionally compiled.
  - `mod.rs` — Module root.
  - `params.rs` — Parameter structs for wallet tools.
  - `tools.rs` — Wallet tool implementations via `#[tool_router]`.

## Key Crates

- `rmcp` — MCP protocol server framework. Tools are defined with `#[tool]` attribute macros and routed via `#[tool_router]`.
- `kaspa-wrpc-client` / `kaspa-rpc-core` — Kaspa wRPC client and RPC types (pinned to a specific `rusty-kaspa` git rev).
- `kaspa-wallet-core` — (optional) HD wallet runtime with BIP-32/BIP-39 support, encrypted storage, and transaction generation.
- `schemars` — JSON Schema generation for tool parameters.

## Conventions

- **Read-only by default**: Without the `wallet` feature, only read/query RPCs are exposed.
- **Tool pattern**: Each tool is an `async fn` on `KaspaMcpServer`, annotated with `#[tool(description = "...")]`. Parameters are separate structs deriving `Deserialize` + `JsonSchema` with `#[schemars(description)]` on each field.
- **Router merging**: RPC tools use `rpc_tool_router`, wallet tools use `wallet_tool_router`. They are merged at startup via `ToolRouter`'s `AddAssign`.
- **Error handling**: Tools return `Result<String, String>` — success is JSON-serialized response, error is `.to_string()` on the RPC error.
- **Hash/address parsing**: Use `parse_hash()` and `parse_address()` helpers in `rpc.rs`.
- **Wallet security**: Secrets are passed as tool parameters (inherent MCP/stdio limitation). Mnemonic is never returned on wallet creation — requires explicit `wallet_export_mnemonic` call. Private keys never appear in tool responses.
