# mcp4kas

Rust MCP (Model Context Protocol) server exposing read-only Kaspa L1 blockchain RPC tools. Runs over stdio transport.

## Build / Test / Run

```bash
cargo build          # compile
cargo test           # run tests
cargo run            # start MCP server (connects to Kaspa node, communicates over stdio)
```

## Environment Variables

- `KASPA_WRPC_URL` — direct wRPC endpoint (e.g. `ws://127.0.0.1:17110`). If unset, uses the default public resolver.
- `KASPA_NETWORK` — network ID (default: `mainnet`). Accepts `mainnet`, `testnet-10`, `testnet-11`, etc.

## Architecture

- `src/main.rs` — Server bootstrap: Kaspa wRPC client connection, MCP server setup, stdio transport.
- `src/rpc.rs` — All MCP tool implementations. Each tool maps to a Kaspa RPC call.

## Key Crates

- `rmcp` — MCP protocol server framework. Tools are defined with `#[tool]` attribute macros and routed via `#[tool_router]`.
- `kaspa-wrpc-client` / `kaspa-rpc-core` — Kaspa wRPC client and RPC types (pinned to a specific `rusty-kaspa` git rev).
- `schemars` — JSON Schema generation for tool parameters.

## Conventions

- **Read-only**: This server only exposes read/query RPCs. No transaction submission or state mutation.
- **Tool pattern**: Each tool is an `async fn` on `KaspaMcpServer` in `rpc.rs`, annotated with `#[tool(description = "...")]`. Parameters are separate structs deriving `Deserialize` + `JsonSchema` with `#[schemars(description)]` on each field.
- **Error handling**: Tools return `Result<String, String>` — success is JSON-serialized response, error is `.to_string()` on the RPC error.
- **Hash/address parsing**: Use `parse_hash()` and `parse_address()` helpers in `rpc.rs`.
