import { copyFileSync, existsSync, mkdirSync } from "node:fs";
import { dirname, resolve } from "node:path";

const platform = process.platform;
const exeName = platform === "win32" ? "demo-mcp.exe" : "demo-mcp";
const destination = resolve("src-tauri/resources/bin", exeName);

const candidates = [
  process.env.DEMO_MCP_BINARY,
  resolve("../demo-mcp/target/release", exeName),
  resolve("../demo-mcp/target/debug", exeName),
].filter(Boolean);

const source = candidates.find((candidate) => existsSync(candidate));

if (!source) {
  throw new Error(
    [
      "Could not find a demo-mcp binary to bundle.",
      "Build it first with `cd ../demo-mcp && cargo build --release`,",
      "or set DEMO_MCP_BINARY=/absolute/path/to/demo-mcp.",
    ].join(" "),
  );
}

mkdirSync(dirname(destination), { recursive: true });
copyFileSync(source, destination);
console.log(`Bundled ${source} -> ${destination}`);
