use std::{
    fs,
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    path::{Component, Path, PathBuf},
};

use serde_json::Value;

// Quality-lint function: run_serve.
pub(super) fn run_serve(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc serve [--dir <dist-dir>] [--host <host>] [--port <port>]";
    let mut dir = PathBuf::from("dist");
    let mut host = "127.0.0.1".to_string();
    let mut port = 4173_u16;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--dir" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                dir = PathBuf::from(value);
                index += 2;
            }
            "--host" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                host = value.clone();
                index += 2;
            }
            "--port" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                port = value
                    .parse::<u16>()
                    .map_err(|_| format!("Invalid --port value `{value}`. Expected 0-65535."))?;
                index += 2;
            }
            "--help" | "-h" => {
                println!("{usage}");
                return Ok(());
            }
            _ => return Err(usage.to_string()),
        }
    }

    serve_dir(&dir, &host, port)
}

// Quality-lint function: serve_dir.
fn serve_dir(dir: &Path, host: &str, port: u16) -> Result<(), String> {
    if !dir.is_dir() {
        return Err(format!(
            "Wex serve failed: `{}` is not a directory. Run `wexc build --out {}` first.",
            dir.display(),
            dir.display()
        ));
    }
    let listener = TcpListener::bind((host, port))
        .map_err(|err| format!("Wex serve failed: cannot bind {host}:{port}: {err}"))?;
    let local_addr = listener
        .local_addr()
        .map_err(|err| format!("Wex serve failed: cannot read local address: {err}"))?;
    println!("Wex serving {} -> http://{local_addr}", dir.display());

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(err) = handle_connection(stream, dir) {
                    eprintln!("{err}");
                }
            }
            Err(err) => eprintln!("Wex serve warning: failed connection: {err}"),
        }
    }
    Ok(())
}

// Quality-lint function: handle_connection.
fn handle_connection(mut stream: TcpStream, dir: &Path) -> Result<(), String> {
    let mut reader = BufReader::new(
        stream
            .try_clone()
            .map_err(|err| format!("Wex serve failed: cannot clone TCP stream: {err}"))?,
    );
    let mut request_line = String::new();
    reader
        .read_line(&mut request_line)
        .map_err(|err| format!("Wex serve failed: cannot read request: {err}"))?;

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();
    if method != "GET" && method != "HEAD" {
        return write_response(
            &mut stream,
            405,
            "text/plain; charset=utf-8",
            b"Method Not Allowed",
        );
    }

    let Some(path) = resolve_request_path(dir, target) else {
        return write_response(&mut stream, 403, "text/plain; charset=utf-8", b"Forbidden");
    };
    if !path.is_file() {
        return write_response(&mut stream, 404, "text/plain; charset=utf-8", b"Not Found");
    }

    let body = fs::read(&path)
        .map_err(|err| format!("Wex serve failed: cannot read `{}`: {err}", path.display()))?;
    if method == "HEAD" {
        return write_head_response(&mut stream, 200, mime_for_path(&path), body.len());
    }
    write_response(&mut stream, 200, mime_for_path(&path), &body)
}

// Quality-lint function: resolve_request_path.
fn resolve_request_path(dir: &Path, target: &str) -> Option<PathBuf> {
    let target = target.split(['?', '#']).next().unwrap_or("/");
    let target = percent_decode_minimal(target)?;
    let relative = target.trim_start_matches('/');
    if relative.is_empty() {
        return Some(root_document_path(dir));
    }
    let relative = Path::new(relative);
    if relative.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    }) {
        return None;
    }
    Some(document_path_for_request(dir.join(relative)))
}

// Quality-lint function: root_document_path.
fn root_document_path(dir: &Path) -> PathBuf {
    let index = dir.join("index.html");
    if index.is_file() {
        return index;
    }
    if let Some(report_html) = report_html_output(dir) {
        return dir.join(report_html);
    }
    index
}

// Quality-lint function: document_path_for_request.
fn document_path_for_request(path: PathBuf) -> PathBuf {
    if path.is_dir() {
        return path.join("index.html");
    }
    path
}

// Quality-lint function: report_html_output.
fn report_html_output(dir: &Path) -> Option<String> {
    let report = fs::read_to_string(dir.join("report.json")).ok()?;
    let json: Value = serde_json::from_str(&report).ok()?;
    let html = json.get("outputs")?.get("html")?.as_str()?;
    let path = Path::new(html);
    if html.is_empty()
        || path.components().any(|component| {
            matches!(
                component,
                Component::ParentDir | Component::Prefix(_) | Component::RootDir
            )
        })
    {
        None
    } else {
        Some(html.to_string())
    }
}

// Quality-lint function: percent_decode_minimal.
fn percent_decode_minimal(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hi = *bytes.get(index + 1)?;
            let lo = *bytes.get(index + 2)?;
            decoded.push((hex_value(hi)? << 4) | hex_value(lo)?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

// Quality-lint function: hex_value.
fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

// Quality-lint function: mime_for_path.
fn mime_for_path(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("xml") => "application/xml; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "application/octet-stream",
    }
}

// Quality-lint function: write_response.
fn write_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    body: &[u8],
) -> Result<(), String> {
    let reason = reason_phrase(status);
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    );
    stream
        .write_all(headers.as_bytes())
        .and_then(|_| stream.write_all(body))
        .map_err(|err| format!("Wex serve failed: cannot write response: {err}"))
}

// Quality-lint function: write_head_response.
fn write_head_response(
    stream: &mut TcpStream,
    status: u16,
    content_type: &str,
    content_length: usize,
) -> Result<(), String> {
    let reason = reason_phrase(status);
    let headers = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {content_length}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(headers.as_bytes())
        .map_err(|err| format!("Wex serve failed: cannot write response: {err}"))
}

// Quality-lint function: reason_phrase.
fn reason_phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    }
}

#[cfg(test)]
mod tests {
    use super::{mime_for_path, percent_decode_minimal, resolve_request_path, root_document_path};
    use std::{fs, path::Path};

    #[test]
    // Quality-lint function: wasm_files_use_application_wasm_mime.
    fn wasm_files_use_application_wasm_mime() {
        assert_eq!(
            mime_for_path(Path::new("ClickCounter.wasm")),
            "application/wasm"
        );
    }

    #[test]
    // Quality-lint function: request_paths_stay_inside_dist.
    fn request_paths_stay_inside_dist() {
        let dir = Path::new("dist");

        assert_eq!(
            resolve_request_path(dir, "/ClickCounter.html?x=1").as_deref(),
            Some(Path::new("dist/ClickCounter.html"))
        );
        assert!(resolve_request_path(dir, "/../secret").is_none());
        assert!(resolve_request_path(dir, "/%2e%2e/secret").is_none());
    }

    #[test]
    // Quality-lint function: directory_request_resolves_to_nested_index_html.
    fn directory_request_resolves_to_nested_index_html() {
        let dir =
            std::env::temp_dir().join(format!("wexc-serve-directory-index-{}", std::process::id()));
        let route_dir = dir.join("cards/card-3");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&route_dir).expect("route dir");
        fs::write(route_dir.join("index.html"), "<!doctype html>").expect("route index");

        assert_eq!(
            resolve_request_path(&dir, "/cards/card-3/").as_deref(),
            Some(route_dir.join("index.html").as_path())
        );

        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    // Quality-lint function: root_uses_report_html_when_index_is_absent.
    fn root_uses_report_html_when_index_is_absent() {
        let dir = std::env::temp_dir().join(format!("wexc-serve-root-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("temp dir");
        fs::write(
            dir.join("report.json"),
            r#"{"outputs":{"html":"ClickCounter.html"}}"#,
        )
        .expect("report");

        assert_eq!(root_document_path(&dir), dir.join("ClickCounter.html"));

        fs::remove_dir_all(&dir).expect("cleanup");
    }

    #[test]
    // Quality-lint function: percent_decode_rejects_invalid_escape_sequences.
    fn percent_decode_rejects_invalid_escape_sequences() {
        assert_eq!(percent_decode_minimal("/a%20b"), Some("/a b".to_string()));
        assert_eq!(percent_decode_minimal("/bad%zz"), None);
    }
}
