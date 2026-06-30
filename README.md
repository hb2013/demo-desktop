# Demo Desktop

Local login and installer app.

Responsibilities:

- Sign in with Clerk.
- Call the web API to create a long-lived device key.
- Store the key in the OS credential manager under `demo/default`.
- Write Codex MCP configuration pointing to the local `demo-mcp` bridge.

This starter currently writes the Codex config path, but packaging/copying the
`demo-mcp` binary must happen before `tauri build`.

## Development

```bash
npm install
npm run tauri:dev
```

## Packaging with demo-mcp

Build the local MCP adapter first:

```bash
cd ../demo-mcp
cargo build --release
```

Then package the desktop app:

```bash
cd ../desktop
npm run tauri:build
```

`npm run tauri:build` copies `../demo-mcp/target/release/demo-mcp` or
`demo-mcp.exe` into `src-tauri/resources/bin/` before Tauri builds the
installer. At runtime, the desktop app copies that bundled binary into the app
data `bin` directory and writes MCP client config to point there.

The default remote MCP endpoint is:

```text
https://demo.elive.us.ci/mcp
```

In CI, set `DEMO_MCP_BINARY=/absolute/path/to/demo-mcp` if the bridge artifact
is downloaded from a release job instead of built beside this project.
