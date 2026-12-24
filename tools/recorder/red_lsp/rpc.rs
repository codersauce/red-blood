//! Asks red how it reads the messages of a JSON-RPC plugin. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/plugin/rpc/recorder.rs`.
use super::*;
use crate::recorder::lsp::{bodies, Stream};

pub fn answers() -> Result<Vec<Value>> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut streams: Vec<Stream> = bodies().into_iter().map(|body| body.then("\n", 1)).collect();
    streams.extend(damaged());
    Ok(streams.iter().map(|stream| {
        let (messages, replies) = runtime.block_on(read(stream));
        json!({"stream": stream.told(), "messages": messages, "replies": replies})
    }).collect())
}

fn damaged() -> Vec<Stream> {
    let body = r#"{"jsonrpc":"2.0","id":"1","result":1}"#;
    vec![
        Stream::new(""), Stream::new("\n"), Stream::new("\r\n"), Stream::new(body), Stream::new(body).then("\r\n", 1), Stream::new(body).then("\r\r\n", 1),
        Stream::new(body).then("\n", 1).then(body, 1).then("\n", 1), Stream::new(body).then("\n", 1).then("{\"jsonrpc\"", 1),
        Stream::new(body).then("\n\n", 1).then(body, 1).then("\n", 1), Stream::new("\n").then(body, 1).then("\n", 1),
        // A line may take 8 MiB, its end included.
        Stream::new(body).then(" ", MAX_FRAME_BYTES - body.len() - 1).then("\n", 1).then(body, 1).then("\n", 1),
        Stream::new(body).then(" ", MAX_FRAME_BYTES - body.len()).then("\n", 1).then(body, 1).then("\n", 1),
        Stream::new(body).then(" ", MAX_FRAME_BYTES - body.len()), Stream::new(body).then(" ", MAX_FRAME_BYTES),
    ]
}

/// The messages up to the first damaged one, and what the plugin is told about it.
async fn read(stream: &Stream) -> (Vec<Value>, Vec<Value>) {
    let (stop, _stopped) = mpsc::unbounded_channel();
    let (closed, _) = watch::channel(None);
    let protocol = Mutex::new(ProtocolState { phase: ConnectionPhase::Ready, next_id: 1, pending: HashMap::new() });
    let (frames, mut outbound) = mpsc::channel::<OutboundFrame>(8);
    let writer = RpcWriter {
        frames,
        byte_budget: Arc::new(Semaphore::new(MAX_QUEUED_BYTES)),
        state: Arc::new(ConnectionState { protocol, stop, closed }),
    };
    let replies = tokio::spawn(async move {
        let mut all = Vec::new();
        while let Some(frame) = outbound.recv().await {
            all.push(json!(String::from_utf8_lossy(&frame.bytes)));
            if let Some(written) = frame.written {
                let _ = written.send(Ok(()));
            }
        }
        all
    });
    let bytes = stream.bytes();
    let mut reader = BufReader::new(&bytes[..]);
    let mut messages = Vec::new();
    let mut frame = Vec::new();
    loop {
        let length = match read_bounded_frame(&mut reader, &mut frame, MAX_FRAME_BYTES).await {
            Ok(Some(length)) => length,
            Ok(None) => break,
            Err(error) => {
                messages.push(json!({"broken": error.to_string()}));
                break;
            }
        };
        match decode_frame(&frame, &writer).await {
            Ok(message) => messages.push(told(message, length)),
            Err(error) => {
                messages.push(json!({"broken": error.to_string(), "because": format!("{error:#}")}));
                break;
            }
        }
        frame.clear();
    }
    drop(writer);
    (messages, replies.await.expect("the replies"))
}

fn told(message: ParsedMessage, length: usize) -> Value {
    match message {
        ParsedMessage::Request { id, method, params } => json!({"request": id, "method": method, "params": params, "bytes": length}),
        ParsedMessage::Notification { method, params } => json!({"notification": method, "params": params, "bytes": length}),
        ParsedMessage::Response { key, outcome: ResponseOutcome::Result(result) } => json!({"answer": key, "result": result}),
        ParsedMessage::Response { key, outcome: ResponseOutcome::Error(error) } => json!({"error": key, "message": error.to_string()}),
        ParsedMessage::Response { key, outcome: ResponseOutcome::Disconnected(reason) } => json!({"lost": key, "message": reason}),
    }
}
