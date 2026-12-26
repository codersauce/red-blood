//! Asks red's private code for one language server. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/lsp/client/recorder.rs`.
use tokio::io::BufReader;

use super::*;
use crate::lsp::ParsedNotification;
use crate::recorder::lines;
use crate::recorder::lsp::{bodies, Stream};

pub(crate) mod scripted;
mod sessions;

pub fn run(lsp: &Path, rpc: &Path) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut streams: Vec<Stream> = bodies().iter().map(framed).collect();
    streams.extend(damaged());
    let read = streams.iter().map(|stream| json!({"stream": stream.told(), "events": runtime.block_on(events(stream))}));
    std::fs::write(rpc.join("language_server.jsonl"), lines(read))?;
    std::fs::write(lsp.join("first_messages.jsonl"), lines(first_messages(&runtime)?))?;
    std::fs::write(lsp.join("sessions.jsonl"), lines(sessions::run(&runtime)?))?;
    std::fs::write(lsp.join("stderr.jsonl"), lines(stderr_lines()))?;
    std::fs::write(lsp.join("saves.jsonl"), lines(saves()))?;
    Ok(())
}

fn framed(body: &Stream) -> Stream {
    let bytes = body.bytes();
    Stream::new(&format!("Content-Length: {}\r\n\r\n", bytes.len())).then(bytes, 1)
}

fn damaged() -> Vec<Stream> {
    let body = r#"{"id":1,"result":1}"#;
    let twice = format!("Content-Length: 19\r\n\r\n{body}");
    let text = |text: String| Stream::new(&text);
    vec![
        text(String::new()), text("\r\n".into()), text("\n".into()), text("x".into()), text("Content-Length: 19".into()),
        text("Content-Length: 19\r\n".into()), text("Content-Length: 19\r\n\r\n".into()), text(format!("Content-Length: 20\r\n\r\n{body}")),
        text(format!("Content-Length: 18\r\n\r\n{body}")), text(format!("Content-Length: 0\r\n\r\n{twice}")), text(format!("{twice}{twice}")),
        text(format!("{twice}{}", &twice[..30])), text(format!("{twice}\r\n{twice}")), text(format!("{twice}garbage")),
        text(format!("Content-Length: 19\n\n{body}")), text(format!("content-length:19\r\n\r\n{body}")), text(format!("CONTENT-LENGTH: \t19 \r\n\r\n{body}")),
        text(format!("Content-Length : 19\r\n\r\n{body}")), text(format!("Content-Length: +19\r\n\r\n{body}")), text(format!("Content-Length: 019\r\n\r\n{body}")),
        text(format!("Content-Length: -19\r\n\r\n{body}")), text(format!("Content-Length: 1 9\r\n\r\n{body}")), text(format!("Content-Length:\r\n\r\n{body}")),
        text(format!("Content-Length: 99999999999999999999\r\n\r\n{body}")), text(format!("Content-Length: 19\r\nContent-Length: 19\r\n\r\n{body}")),
        text(format!("Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: 19\r\n\r\n{body}")),
        text(format!("X: a:b\r\nContent-Length: 19\r\nY:\r\n\r\n{body}")), text(format!("no colon\r\nContent-Length: 19\r\n\r\n{body}")),
        text(format!("Content-Type: x\r\n\r\n{body}")), text(format!("Content-Length: 19\r\r\n\r\n{body}")), text(format!("a panic: at x\n{twice}")),
        Stream::new("X: ").then([0xff], 1).then(format!("\r\nContent-Length: 19\r\n\r\n{body}"), 1),
        // The headers may take 16 KiB, the empty line included.
        Stream::new("X: ").then("a", 16 * 1024 - 5 - 20 - 2).then(format!("\r\nContent-Length: 19\r\n\r\n{body}"), 1),
        Stream::new("X: ").then("a", 16 * 1024 - 5 - 20 - 1).then(format!("\r\nContent-Length: 19\r\n\r\n{body}"), 1),
        Stream::new("X: ").then("a", 16 * 1024 - 4).then("\n", 1), Stream::new("X: ").then("a", 16 * 1024 - 3).then("\n", 1),
        Stream::new("X: ").then("a", 16 * 1024 - 3), Stream::new("X: ").then("a", 20_000),
        // A message may take 16 MiB.
        Stream::new("Content-Length: 16777216\r\n\r\n").then("{\"id\":1,\"result\":1", 1).then(" ", 16 * 1024 * 1024 - 19).then("}", 1).then(&twice, 1),
        Stream::new("Content-Length: 16777217\r\n\r\n").then("{\"id\":1,\"result\":1", 1).then(" ", 16 * 1024 * 1024 - 18).then("}", 1).then(&twice, 1),
    ]
}

/// What the task that reads a server's output hands to the editor, from `RealLspClient::start`.
async fn events(stream: &Stream) -> Vec<Value> {
    let bytes = stream.bytes();
    let mut reader = BufReader::new(&bytes[..]);
    let (sender, mut receiver) = mpsc::channel(512);
    loop {
        let body = match read_lsp_frame(&mut reader).await {
            Ok(Some(body)) => body,
            Ok(None) => break,
            Err(error) => {
                let _ = sender.send(InboundMessage::ProcessingError(error)).await;
                break;
            }
        };
        if let Err(error) = process_lsp_message(&body, &sender).await {
            let _ = sender.send(InboundMessage::ProcessingError(error)).await;
            break;
        }
    }
    drop(sender);
    let mut all = Vec::new();
    while let Some(message) = receiver.recv().await {
        all.push(told(message));
    }
    all
}

pub(crate) fn told(message: InboundMessage) -> Value {
    match message {
        InboundMessage::Message(message) => json!({"answer": message.id, "result": message.result}),
        InboundMessage::Notification(ParsedNotification::PublishDiagnostics(params)) => json!({"diagnostics": params}),
        InboundMessage::Notification(ParsedNotification::Progress(params)) => json!({"progress": params}),
        InboundMessage::UnknownNotification(message) => json!({"notification": message.method, "params": message.params}),
        InboundMessage::ServerRequest(message) => json!({"request": message.id, "method": message.method, "params": message.params}),
        InboundMessage::Error(error) => json!({"error": error.id, "code": error.code, "message": error.message, "data": error.data}),
        InboundMessage::RequestError { id, error } => json!({"failed": id, "message": error.to_string()}),
        InboundMessage::ServerStderr(line) => json!({"stderr": line}),
        InboundMessage::ServerProblem { key, problem } => json!({"problem": format!("{problem:?}"), "server": key}),
        InboundMessage::ProcessingError(error) => json!({"broken": error.to_string()}),
        InboundMessage::StartupFailure { key, message } => json!({"not_started": key, "message": message}),
        InboundMessage::ClientFailure { source, error } => json!({"lost": source.key, "message": error.to_string()}),
    }
}

/// The first message, which tells a server what red can do. The number of the process is replaced by 1.
fn first_messages(runtime: &tokio::runtime::Runtime) -> anyhow::Result<Vec<Value>> {
    let servers = [
        json!({"command": "gopls"}),
        json!({"command": "rust-analyzer", "initialization_options": {"cargo": {"features": "all"}}}),
        json!({"command": "/opt/rust-analyzer", "workspace_name": "named é"}),
        json!({"command": "rust-glancer"}),
        json!({"command": "typescript-language-server", "args": ["--stdio"], "initialization_options": null}),
    ];
    let mut all = Vec::new();
    for (server, root) in servers.iter().flat_map(|server| ["/work/project", "/", "/a b/é"].map(|root| (server, root))) {
        let mut config: LanguageServerConfig = serde_json::from_value(server.clone())?;
        config.command = server["command"].as_str().unwrap_or_default().to_string();
        let (sender, mut sent) = mpsc::channel(8);
        let (_events, receiver) = mpsc::channel(8);
        let mut client = RealLspClient::with_test_channels(sender, receiver, config, PathBuf::from(root));
        client.initialized = false;
        runtime.block_on(client.initialize())?;
        let Ok(OutboundMessage::Request(request)) = sent.try_recv() else { anyhow::bail!("no first message") };
        let mut params = request.params;
        params["processId"] = json!(1);
        all.push(json!({"server": server, "root": root, "method": request.method, "params": params}));
    }
    Ok(all)
}

fn stderr_lines() -> Vec<Value> {
    [
        "", "  ", "info: starting", "error: something", "Error: x", "FATAL: x", "fatal error", "[fatal] x", " [FATAL] x", "x fatal", "thread 'main' panicked at src/a.rs:1:2:",
        "note: thread 'x' did it", "PANICKED", "unthread 'x'",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'stable-aarch64-apple-darwin'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain '1.80.0-aarch64-apple-darwin'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain '1.80-aarch64-apple-darwin'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'nightly-2024-01-01-x86_64-unknown-linux-gnu'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'mine-x'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'stable'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'stable-'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'stable-a b'.",
        "error: Unknown binary 'rust-analyzer' in official toolchain 'stable-x'",
        "error: Unknown binary 'rustc' in official toolchain 'stable-x'.",
    ]
    .iter()
    .map(|line| json!({"line": line, "shown": should_surface_server_stderr(line), "toolchain": missing_rust_analyzer(line)}))
    .collect()
}

/// Whether a save is told to the server, and with the text or without.
fn saves() -> Vec<Value> {
    [
        json!(null), json!({}), json!({"textDocumentSync": 0}), json!({"textDocumentSync": 1}), json!({"textDocumentSync": 2}),
        json!({"textDocumentSync": {}}), json!({"textDocumentSync": {"save": true}}), json!({"textDocumentSync": {"save": false}}),
        json!({"textDocumentSync": {"save": {}}}), json!({"textDocumentSync": {"save": {"includeText": true}}}),
        json!({"textDocumentSync": {"save": {"includeText": false}, "change": 1, "openClose": false}}), json!({"textDocumentSync": {"change": 2}}),
    ]
    .iter()
    .map(|features| {
        let read: Option<ServerCapabilities> = serde_json::from_value(features.clone()).expect("known features");
        let mut params = json!({"textDocument": {"uri": "file:///a"}, "text": "t"});
        let sent = prepare_did_save(&mut params, read.as_ref());
        json!({"capabilities": features, "params": sent.then_some(params)})
    })
    .collect()
}
