//! `silica-lan-sync <vault> [--port 8787] [--token 123456]`
//! Prints the LAN Direct pairing details and serves the vault until stopped.

use silica_lan_sync::{local_ip, serve};
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(vault) = args
        .first()
        .filter(|a| !a.starts_with("--"))
        .map(PathBuf::from)
    else {
        eprintln!("usage: silica-lan-sync <vault> [--port 8787] [--token CODE]");
        std::process::exit(2);
    };
    let mut port: u16 = 8787;
    let mut token: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                if let Some(v) = args.get(i + 1).and_then(|v| v.parse().ok()) {
                    port = v;
                }
                i += 2;
            }
            "--token" => {
                token = args.get(i + 1).cloned();
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }
    let token =
        token.unwrap_or_else(|| format!("{:06}", (silica_lan_sync::now_ms() / 1000) % 1_000_000));
    let ip = local_ip();
    let cfg_dir = vault.join(".obsidian");
    let _ = std::fs::create_dir_all(&cfg_dir);
    let cfg = serde_json::json!({ "port": port, "token": token, "enabled": true });
    let _ = std::fs::write(
        cfg_dir.join("lan-sync.json"),
        serde_json::to_string_pretty(&cfg).unwrap(),
    );
    println!("Silica LAN Direct");
    println!("  vault: {}", vault.display());
    println!("  address: {ip}");
    println!("  port: {port}");
    println!("  pairing code: {token}");
    println!("Open the vault on your phone, choose Sync -> LAN Direct, and enter these values.");
    if let Err(e) = serve(vault, port, token) {
        eprintln!("lan sync hub failed: {e}");
        std::process::exit(1);
    }
}
