//! Stand-in language servers for recordings of the whole editor. Part of `tools/recorder`, not of red. `copy-lsp` puts it
//! at `src/lsp/client/recorder/scripted.rs`.
//!
//! There's no process: a recording says what each server writes. Every recording is played on a thread of its own.
use std::cell::RefCell;

use super::super::*;
use super::sessions::read_sent;

struct Server {
    sent: mpsc::Receiver<OutboundMessage>,
    to_red: mpsc::Sender<InboundMessage>,
    /// Red's number of each request, in the order it sent them.
    requests: Vec<i64>,
    rustup_home: Option<String>,
}

thread_local! {
    /// In the order that red started them. `None` lets red start real programs.
    static SERVERS: RefCell<Option<Vec<Server>>> = const { RefCell::new(None) };
}

pub fn enable() {
    SERVERS.with_borrow_mut(|servers| *servers = Some(Vec::new()));
}

pub fn enabled() -> bool {
    SERVERS.with_borrow(Option::is_some)
}

/// Stands in for `RealLspClient::start`. No program is ever found in a folder called `/missing`.
pub(in crate::lsp::client) fn start(config: &LanguageServerConfig, root: &Path) -> Option<Result<RealLspClient, LspError>> {
    SERVERS.with_borrow_mut(|servers| {
        let servers = servers.as_mut()?;
        if config.command.starts_with("/missing/") {
            return Some(Err(std::io::Error::from_raw_os_error(2).into()));
        }
        let (sender, sent) = mpsc::channel(4096);
        let (to_red, events) = mpsc::channel(512);
        let mut client = RealLspClient::with_test_channels(sender, events, config.clone(), root.to_path_buf());
        client.initialized = false;
        servers.push(Server { sent, to_red, requests: Vec::new(), rustup_home: config.env.get("RUSTUP_HOME").cloned() });
        Some(Ok(client))
    })
}

/// A server writes a message. `to` is the number of the request it answers, from 1.
pub async fn say(server: usize, mut message: Value, to: Option<usize>) {
    let found = SERVERS.with_borrow(|servers| {
        let server = servers.as_ref()?.get(server)?;
        Some((server.to_red.clone(), to.map(|to| server.requests.get(to.checked_sub(1)?).copied())))
    });
    let Some((to_red, id)) = found else { return };
    match id {
        Some(None) => return, // Red hasn't asked that much.
        Some(Some(id)) => message["id"] = json!(id),
        None => {}
    }
    if let Err(error) = process_lsp_message(message.to_string().as_bytes(), &to_red).await {
        let _ = to_red.send(InboundMessage::ProcessingError(error)).await;
    }
}

/// How many requests red has sent to a server.
pub fn asked(server: usize) -> usize {
    SERVERS.with_borrow(|servers| servers.as_ref().and_then(|servers| servers.get(server)).map_or(0, |server| server.requests.len()))
}

/// The connection to a server breaks. If the reason is rustup's message that rust-analyzer is missing, the server has
/// ended with that message instead.
pub async fn fail(server: usize, reason: String) {
    let found = SERVERS.with_borrow(|servers| servers.as_ref()?.get(server).map(|server| (server.to_red.clone(), server.rustup_home.clone())));
    let Some((to_red, rustup_home)) = found else { return };
    let error = match missing_rust_analyzer(&reason) {
        Some(toolchain) => LspError::MissingRustAnalyzer { toolchain: toolchain.to_owned(), rustup_home },
        None => LspError::ProtocolError(reason),
    };
    let _ = to_red.send(InboundMessage::ProcessingError(error)).await;
}

/// What red has sent to each server since the last look.
pub fn sent() -> Vec<(usize, Value)> {
    SERVERS.with_borrow_mut(|servers| {
        let mut all = Vec::new();
        for (index, server) in servers.iter_mut().flatten().enumerate() {
            let messages = read_sent(&mut server.sent, &mut server.requests).expect("red sends JSON");
            all.extend(messages.into_iter().map(|message| (index, message)));
        }
        all
    })
}

/// Moves everything that waits for a time: later if `back` is set, and sooner otherwise.
pub(in crate::lsp) fn postpone(client: &mut RealLspClient, by: Duration, back: bool) {
    let moved = |time: &mut Instant| if back { *time += by } else { *time -= by };
    client.pending_responses.values_mut().for_each(|request| moved(&mut request.timestamp));
    client.pending_diagnostics.values_mut().for_each(moved);
}
