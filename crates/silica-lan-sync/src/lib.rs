//! LAN Direct sync hub for Silica: a tiny HTTP/1.1 server over the vault folder.
//!
//! Protocol v1 (shared with the Android app's `SyncEngine.kt`):
//!   GET    /v1/ping                 -> {"app":"silica-lan-sync","version":1,"vault":"..."}
//!   GET    /v1/manifest             -> {"files":[{"path","sha256","size","mtime"}]}
//!   GET    /v1/file?path=<p>        -> raw bytes
//!   PUT    /v1/file?path=<p>&mtime= -> write raw bytes (atomic rename)
//!   DELETE /v1/file?path=<p>        -> remove
//! All routes except /v1/ping require `X-Silica-Token`.
//! Only plain files move; `workspace.json`, version snapshots and sync markers are excluded.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

pub const APP: &str = "silica-lan-sync";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, Serialize)]
pub struct ManifestEntry {
    pub path: String,
    pub sha256: String,
    pub size: u64,
    pub mtime: u64,
}

pub fn is_excluded(path: &str) -> bool {
    let p = path.replace('\\', "/");
    p == ".obsidian/workspace.json"
        || p.starts_with(".obsidian/.silica-versions/")
        || p.starts_with(".obsidian/.silica-lan-state")
        || p.starts_with(".obsidian/.silica-flashcards.json")
        || p == ".obsidian/lan-sync.json"
        || p == ".stfolder"
        || p.starts_with(".stfolder/")
        || p == ".stignore"
        || p.contains(".sync-conflict-")
        || p.starts_with(".trash/")
}

fn is_safe_rel(raw: &str) -> Option<String> {
    let cleaned = raw.replace('\\', "/");
    let mut parts = Vec::new();
    for c in Path::new(&cleaned).components() {
        match c {
            Component::Normal(s) => parts.push(s.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return None,
        }
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join("/"))
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn mtime_ms(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn walk_vault(root: &Path) -> Vec<(String, PathBuf)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = entry.path();
            let rel = match path.strip_prefix(root) {
                Ok(r) => r.to_string_lossy().replace('\\', "/"),
                Err(_) => continue,
            };
            if is_excluded(&rel) || name == ".silica-tmp" {
                continue;
            }
            let Ok(meta) = entry.metadata() else { continue };
            if meta.is_dir() {
                if name.starts_with('.') && name != ".obsidian" {
                    continue;
                }
                if rel == ".obsidian/.silica-versions" {
                    continue;
                }
                walk(root, &path, out);
            } else if meta.is_file() {
                out.push((rel, path));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

pub fn manifest(root: &Path) -> Vec<ManifestEntry> {
    walk_vault(root)
        .into_iter()
        .filter_map(|(rel, path)| {
            let bytes = fs::read(&path).ok()?;
            let meta = fs::metadata(&path).ok()?;
            Some(ManifestEntry {
                sha256: sha256_hex(&bytes),
                size: bytes.len() as u64,
                mtime: mtime_ms(&meta),
                path: rel,
            })
        })
        .collect()
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                let hex = std::str::from_utf8(&b[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                if let Some(v) = hex {
                    out.push(v);
                    i += 3;
                } else {
                    out.push(b[i]);
                    i += 1;
                }
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        if percent_decode(k) == key {
            Some(percent_decode(v))
        } else {
            None
        }
    })
}

fn respond(stream: &mut TcpStream, status: &str, ctype: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nConnection: close\r\nCache-Control: no-store\r\n\r\n",
        body.len()
    )?;
    stream.write_all(body)?;
    stream.flush()
}

fn json_error(stream: &mut TcpStream, status: &str, msg: &str) {
    let body = serde_json::json!({ "error": msg }).to_string();
    let _ = respond(stream, status, "application/json", body.as_bytes());
}

fn handle(root: &Path, token: &str, mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
    let mut reader = match stream.try_clone() {
        Ok(s) => BufReader::new(s),
        Err(_) => return,
    };
    let mut line = String::new();
    if reader.read_line(&mut line).is_err() {
        return;
    }
    let parts: Vec<&str> = line.split_whitespace().collect();
    if parts.len() < 2 {
        return;
    }
    let method = parts[0].to_string();
    let target = parts[1].to_string();
    let mut headers = std::collections::HashMap::new();
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).is_err() || h == "\r\n" || h == "\n" || h.is_empty() {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let content_len: usize = headers
        .get("content-length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    // Drain the body before any response so rejecting a request never leaves
    // unread bytes in the socket buffer (Linux sends RST and hides the error).
    if content_len > 64 * 1024 * 1024 {
        json_error(&mut stream, "413 Payload Too Large", "body too large");
        return;
    }
    let mut request_body = Vec::new();
    if content_len > 0 {
        request_body.resize(content_len, 0);
        if reader.read_exact(&mut request_body).is_err() {
            json_error(&mut stream, "400 Bad Request", "short body");
            return;
        }
    }
    let (path_part, query) = target.split_once('?').unwrap_or((&target, ""));
    let provided = headers
        .get("x-silica-token")
        .map(|s| s.as_str())
        .unwrap_or("");
    let authed = provided == token;

    if method == "GET" && path_part == "/v1/ping" {
        if !authed {
            json_error(&mut stream, "401 Unauthorized", "bad pairing code");
            return;
        }
        let body = serde_json::json!({
            "app": APP,
            "version": VERSION,
            "vault": root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
        })
        .to_string();
        let _ = respond(&mut stream, "200 OK", "application/json", body.as_bytes());
        return;
    }
    if !authed {
        json_error(&mut stream, "401 Unauthorized", "bad pairing code");
        return;
    }

    match (method.as_str(), path_part) {
        ("GET", "/v1/manifest") => {
            let body = serde_json::json!({ "files": manifest(root) }).to_string();
            let _ = respond(&mut stream, "200 OK", "application/json", body.as_bytes());
        }
        ("GET", "/v1/file") => {
            let Some(rel) = query_param(query, "path").and_then(|p| is_safe_rel(&p)) else {
                json_error(&mut stream, "400 Bad Request", "bad path");
                return;
            };
            if is_excluded(&rel) {
                json_error(&mut stream, "403 Forbidden", "excluded path");
                return;
            }
            match fs::read(root.join(&rel)) {
                Ok(bytes) => {
                    let _ = respond(&mut stream, "200 OK", "application/octet-stream", &bytes);
                }
                Err(_) => json_error(&mut stream, "404 Not Found", "no such file"),
            }
        }
        ("PUT", "/v1/file") => {
            let Some(rel) = query_param(query, "path").and_then(|p| is_safe_rel(&p)) else {
                json_error(&mut stream, "400 Bad Request", "bad path");
                return;
            };
            if is_excluded(&rel) {
                json_error(&mut stream, "403 Forbidden", "excluded path");
                return;
            }
            let body = request_body;
            let dest = root.join(&rel);
            if let Some(parent) = dest.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    json_error(&mut stream, "500 Internal Server Error", &e.to_string());
                    return;
                }
            }
            let tmp = dest.with_file_name(format!(
                ".{}.silica-tmp",
                dest.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ));
            let res = fs::write(&tmp, &body).and_then(|_| fs::rename(&tmp, &dest));
            match res {
                Ok(_) => {
                    let _ = respond(&mut stream, "200 OK", "application/json", b"{\"ok\":true}");
                }
                Err(e) => {
                    let _ = fs::remove_file(&tmp);
                    json_error(&mut stream, "500 Internal Server Error", &e.to_string());
                }
            }
        }
        ("DELETE", "/v1/file") => {
            let Some(rel) = query_param(query, "path").and_then(|p| is_safe_rel(&p)) else {
                json_error(&mut stream, "400 Bad Request", "bad path");
                return;
            };
            if is_excluded(&rel) {
                json_error(&mut stream, "403 Forbidden", "excluded path");
                return;
            }
            match fs::remove_file(root.join(&rel)) {
                Ok(_) => {
                    let _ = respond(&mut stream, "200 OK", "application/json", b"{\"ok\":true}");
                }
                Err(_) => json_error(&mut stream, "404 Not Found", "no such file"),
            }
        }
        _ => json_error(&mut stream, "404 Not Found", "no route"),
    }
}

/// Binds the hub and serves until the process exits.
pub fn serve(root: PathBuf, port: u16, token: String) -> std::io::Result<()> {
    fs::create_dir_all(&root)?;
    let listener = TcpListener::bind(("0.0.0.0", port))?;
    let root = Arc::new(root);
    let token = Arc::new(token);
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let root = root.clone();
        let token = token.clone();
        thread::spawn(move || handle(&root, &token, stream));
    }
    Ok(())
}

/// Best-effort LAN address of this machine (UDP connect sends no packets).
pub fn local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("8.8.8.8:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into())
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpStream as ClientStream;

    fn request(port: u16, method: &str, path: &str, token: &str, body: &[u8]) -> (u16, Vec<u8>) {
        let mut s = ClientStream::connect(("127.0.0.1", port)).unwrap();
        write!(
            s,
            "{method} {path} HTTP/1.1\r\nHost: localhost\r\nX-Silica-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        )
        .unwrap();
        s.write_all(body).unwrap();
        let mut buf = Vec::new();
        s.read_to_end(&mut buf).unwrap();
        let text = String::from_utf8_lossy(&buf);
        let code: u16 = text
            .lines()
            .next()
            .unwrap()
            .split_whitespace()
            .nth(1)
            .unwrap()
            .parse()
            .unwrap();
        let body = buf
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .map(|i| buf[i + 4..].to_vec())
            .unwrap_or_default();
        (code, body)
    }

    #[test]
    fn round_trips_manifest_and_rejects_bad_tokens_and_traversal() {
        let dir = std::env::temp_dir().join(format!("silica-lan-sync-test-{}", now_ms()));
        fs::create_dir_all(dir.join("Notes")).unwrap();
        fs::write(dir.join("Notes/A.md"), "hello").unwrap();
        fs::write(dir.join(".obsidian/workspace.json"), "{}").unwrap_or(());
        fs::create_dir_all(dir.join(".obsidian")).unwrap();
        fs::write(dir.join(".obsidian/workspace.json"), "{}").unwrap();
        let port = {
            let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
            l.local_addr().unwrap().port()
        };
        let root = dir.clone();
        std::thread::spawn(move || {
            let _ = serve(root, port, "424242".into());
        });
        std::thread::sleep(std::time::Duration::from_millis(150));
        assert_eq!(request(port, "GET", "/v1/ping", "424242", b"").0, 200);
        assert_eq!(request(port, "GET", "/v1/ping", "000000", b"").0, 401);
        let (code, body) = request(port, "GET", "/v1/manifest", "424242", b"");
        assert_eq!(code, 200);
        let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
        let files: Vec<String> = json["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["path"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(files, vec!["Notes/A.md".to_string()]);
        assert_eq!(
            request(
                port,
                "PUT",
                "/v1/file?path=Notes%2FB.md&mtime=1",
                "424242",
                b"world"
            )
            .0,
            200
        );
        assert_eq!(fs::read(dir.join("Notes/B.md")).unwrap(), b"world");
        assert_eq!(
            request(port, "GET", "/v1/file?path=Notes%2FB.md", "424242", b"").0,
            200
        );
        assert_eq!(
            request(port, "PUT", "/v1/file?path=..%2Fescape.md", "424242", b"x").0,
            400
        );
        assert_eq!(
            request(
                port,
                "PUT",
                "/v1/file?path=.obsidian%2Fworkspace.json",
                "424242",
                b"x"
            )
            .0,
            403
        );
        assert_eq!(
            request(port, "DELETE", "/v1/file?path=Notes%2FB.md", "424242", b"").0,
            200
        );
        assert!(!dir.join("Notes/B.md").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
