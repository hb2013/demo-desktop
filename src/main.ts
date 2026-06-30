import { invoke } from "@tauri-apps/api/core";
import { Clerk } from "@clerk/clerk-js";
import "./styles.css";

const publishableKey = import.meta.env.VITE_CLERK_PUBLISHABLE_KEY;
const apiBaseUrl = import.meta.env.VITE_DEMO_API_BASE_URL ?? "https://demo.elive.us.ci";
const root = document.querySelector<HTMLDivElement>("#app");

if (!root) {
  throw new Error("Missing #app");
}

const app = root;

function render(message = "") {
  app.innerHTML = `
    <section class="shell">
      <h1>Demo Desktop</h1>
      <p>Sign in to create a long-lived local MCP key and store it in your OS credential manager.</p>
      <div class="actions">
        <button id="login">Sign in and install MCP</button>
        <button id="clear">Clear local key</button>
      </div>
      <pre>${message}</pre>
    </section>
  `;
}

async function createDeviceKey(token: string) {
  const device = await invoke<{
    name: string;
    deviceName: string;
    platform: string;
  }>("device_info");

  const response = await fetch(`${apiBaseUrl}/api/device-keys`, {
    method: "POST",
    headers: {
      "content-type": "application/json",
      authorization: `Bearer ${token}`,
    },
    body: JSON.stringify(device),
  });

  if (!response.ok) {
    throw new Error(`Failed to create device key: ${response.status} ${await response.text()}`);
  }

  return (await response.json()) as { apiKey: string; id: string; prefix: string };
}

async function loginAndInstall() {
  if (!publishableKey) {
    throw new Error("VITE_CLERK_PUBLISHABLE_KEY is required");
  }

  const clerk = new Clerk(publishableKey);
  await clerk.load();
  await clerk.openSignIn();

  const token = await clerk.session?.getToken();
  if (!token) {
    throw new Error("No Clerk session token was returned");
  }

  const key = await createDeviceKey(token);
  await invoke("store_api_key", { apiKey: key.apiKey });
  await invoke("install_mcp_bridge");
  await invoke("write_codex_config", { remoteMcpUrl: `${apiBaseUrl}/mcp` });
  render(`Installed key ${key.prefix}\nCodex MCP config updated.`);
}

render();

app.addEventListener("click", async (event) => {
  const target = event.target as HTMLElement;
  try {
    if (target.id === "login") {
      render("Signing in...");
      await loginAndInstall();
    }

    if (target.id === "clear") {
      await invoke("delete_api_key");
      render("Local key deleted.");
    }
  } catch (error) {
    render(error instanceof Error ? error.message : String(error));
  }
});
