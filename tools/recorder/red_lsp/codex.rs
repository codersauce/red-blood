//! Asks red how it reads the messages of Codex. Part of `tools/recorder`, not of red.
//! `setup` puts it at `src/codex/recorder.rs`.
use super::*;
use crate::recorder::lsp::{bodies, Stream};

pub fn answers() -> Result<Vec<Value>> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let mut streams: Vec<Stream> = bodies().into_iter().map(|body| body.then("\n", 1)).collect();
    streams.extend(damaged());
    Ok(streams.iter().map(|stream| json!({"stream": stream.told(), "messages": runtime.block_on(read(stream))})).collect())
}

fn damaged() -> Vec<Stream> {
    let body = r#"{"id":"red-1","result":1}"#;
    let long = |start: &str, more: usize| Stream::new(start).then(" ", APP_FRAME_BYTES - start.len() + more);
    vec![
        Stream::new(""), Stream::new("\n"), Stream::new(body), Stream::new(body).then("\r\n", 1), Stream::new(body).then("\n", 1).then(body, 1),
        long(body, 0).then("\n", 1).then(body, 1).then("\n", 1), long(body, 1).then("\n", 1).then(body, 1).then("\n", 1),
        long(body, 1000).then("\n", 1).then(body, 1).then("\n", 1), long(body, 1), long(body, 0),
        long("{\"id\": 7,\"x\":", 9).then("\n", 1), long("{\"id\":7,\"x\":", 9).then("\n", 1), long("{\"id\":-7.5,\"x\":", 9).then("\n", 1),
        long("{\"id\":\"a\\nb\",\"x\":", 9).then("\n", 1), long("{\"id\":null,\"x\":", 9).then("\n", 1), long("{\"id\":{},\"x\":", 9).then("\n", 1),
        long("{\"method\":\"x\",\"id\":1", 9).then("\n", 1), long("{\"id\":", 9).then("\n", 1), long(" {\"id\":1", 9).then("\n", 1),
    ]
}

async fn read(stream: &Stream) -> Vec<Value> {
    let bytes = stream.bytes();
    let mut reader = BufReader::new(&bytes[..]);
    let mut all = Vec::new();
    loop {
        match read_frame(&mut reader).await {
            Ok(None) => return all,
            Ok(Some(Frame::Message(value))) => all.push(json!({"message": value})),
            Ok(Some(Frame::Oversized { id, bytes })) => {
                all.push(json!({"oversized": bytes, "id": id, "message": frame_too_large_message(bytes)}));
            }
            Err(error) => {
                all.push(json!({"broken": error.to_string()}));
                return all;
            }
        }
    }
}
