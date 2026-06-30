use keyring::Entry;
use serde::Serialize;
use std::{env, fs, path::PathBuf};
use tauri::Manager;
use toml_edit::{value, DocumentMut};

const CREDENTIAL_SERVICE: &str = "demo";
const CREDENTIAL_ACCOUNT: &str = "default";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DeviceInfo {
    name: String,
    device_name: String,
    platform: String,
}

#[tauri::command]
fn store_api_key(api_key: String) -> Result<(), String> {
    Entry::new(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT)
        .map_err(|error| error.to_string())?
        .set_password(&api_key)
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn delete_api_key() -> Result<(), String> {
    Entry::new(CREDENTIAL_SERVICE, CREDENTIAL_ACCOUNT)
        .map_err(|error| error.to_string())?
        .delete_credential()
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn device_info() -> DeviceInfo {
    let hostname = env::var("COMPUTERNAME")
        .or_else(|_| env::var("HOSTNAME"))
        .unwrap_or_else(|_| "Local device".to_string());
    let platform = format!("{}-{}", env::consts::OS, env::consts::ARCH);

    DeviceInfo {
        name: hostname.clone(),
        device_name: hostname,
        platform,
    }
}

#[tauri::command]
fn install_mcp_bridge(app: tauri::AppHandle) -> Result<String, String> {
    let source = bundled_bridge_path(&app)?;
    if !source.exists() {
        return Err(format!(
            "Bundled demo-mcp binary was not found at {}",
            source.display()
        ));
    }

    let target = installed_bridge_path(&app)?;
    if let Some(parent) = target.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    fs::copy(&source, &target).map_err(|error| error.to_string())?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = fs::metadata(&target)
            .map_err(|error| error.to_string())?
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&target, permissions).map_err(|error| error.to_string())?;
    }

    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
fn write_codex_config(app: tauri::AppHandle, remote_mcp_url: String) -> Result<(), String> {
    let config_path = codex_config_path()?;
    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }

    let existing = fs::read_to_string(&config_path).unwrap_or_default();
    let mut doc = existing
        .parse::<DocumentMut>()
        .unwrap_or_else(|_| DocumentMut::new());

    let bridge_path = installed_bridge_path(&app)?;

    doc["mcp_servers"]["demo"]["command"] = value(bridge_path.to_string_lossy().to_string());
    doc["mcp_servers"]["demo"]["args"] = toml_edit::Array::default().into();
    doc["mcp_servers"]["demo"]["env"]["DEMO_MCP_URL"] = value(remote_mcp_url);
    doc["mcp_servers"]["demo"]["startup_timeout_sec"] = value(10);
    doc["mcp_servers"]["demo"]["tool_timeout_sec"] = value(60);

    fs::write(config_path, doc.to_string()).map_err(|error| error.to_string())
}

fn codex_config_path() -> Result<PathBuf, String> {
    let home = dirs::home_dir().ok_or_else(|| "Could not locate home directory".to_string())?;
    Ok(home.join(".codex").join("config.toml"))
}

fn installed_bridge_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|error| error.to_string())?;
    let exe_name = if cfg!(windows) {
        "demo-mcp.exe"
    } else {
        "demo-mcp"
    };
    Ok(data_dir.join("bin").join(exe_name))
}

fn bundled_bridge_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let resource_dir = app.path().resource_dir().map_err(|error| error.to_string())?;
    let exe_name = if cfg!(windows) {
        "demo-mcp.exe"
    } else {
        "demo-mcp"
    };
    Ok(resource_dir.join("bin").join(exe_name))
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            store_api_key,
            delete_api_key,
            device_info,
            install_mcp_bridge,
            write_codex_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
