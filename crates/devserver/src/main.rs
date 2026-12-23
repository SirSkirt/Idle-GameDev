//! `cargo run` serves the real UI with the real Rust rules at http://localhost:8080.
//! Add `-- --lan` to open it to other devices on your network (everyone shares one save).

use idle_gamedev_core::session::Session;
use serde_json::Value;
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

fn main() -> std::io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let save = env::var("IDLE_SAVE").map_or_else(|_| root.join("target/dev-save.json"), Into::into);
    let host = if env::args().any(|a| a == "--lan") { "0.0.0.0" } else { "127.0.0.1" };
    let port = env::var("PORT").unwrap_or_else(|_| "8080".into());
    let listener = TcpListener::bind(format!("{host}:{port}"))?;
    println!("Idle GameDev dev server: http://localhost:{port}  (listening on {host})");
    let mut session = Session::open(save, now_ms());
    for stream in listener.incoming().flatten() {
        // One request at a time is plenty here. The timeout stops an idle connection from blocking it.
        let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
        let _ = handle(stream, &mut session, &root.join("ui"));
    }
    Ok(())
}

fn handle(mut stream: TcpStream, session: &mut Session, ui: &Path) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?.take(4_000_000));
    let mut line = String::new();
    reader.read_line(&mut line)?;
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or("/"));
    let (method, path) = (method.to_owned(), path.split('?').next().unwrap_or("/").to_owned());
    let mut length = 0usize;
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? == 0 || header.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = header.split_once(':') {
            if k.eq_ignore_ascii_case("content-length") {
                length = v.trim().parse().unwrap_or(0).min(4_000_000);
            }
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;

    if method == "POST" {
        let args: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        return match call(session, path.trim_start_matches("/api/"), &args) {
            Ok(v) => respond(&mut stream, "200 OK", "application/json", v.to_string().as_bytes()),
            Err(e) => respond(&mut stream, "400 Bad Request", "text/plain", e.as_bytes()),
        };
    }
    let name = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
    let kind = match name.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    };
    match fs::read(ui.join(name)) {
        Ok(bytes) if !name.contains("..") => respond(&mut stream, "200 OK", kind, &bytes),
        _ => respond(&mut stream, "404 Not Found", "text/plain", b"Not found"),
    }
}

/// The same commands the Tauri app offers, plus `skip` for testing offline progress.
fn call(session: &mut Session, name: &str, args: &Value) -> Result<Value, String> {
    let now = now_ms();
    Ok(match name {
        "tick" => session.tick(now, args["paused"] == true),
        "act" => session.act(serde_json::from_value(args["action"].clone()).map_err(|e| e.to_string())?, now),
        "dismiss_away" => session.dismiss_away(),
        "export_save" => Value::String(session.export()),
        "import_save" => session.import(args["text"].as_str().unwrap_or(""), now),
        "reset_game" => session.reset(now),
        "skip" => {
            session.pretend_elapsed(args["seconds"].as_f64().unwrap_or(0.0));
            session.tick(now, false)
        }
        _ => return Err("Unknown command".into()),
    })
}

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n", body.len())?;
    stream.write_all(body)
}
