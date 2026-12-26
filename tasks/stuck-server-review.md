model: ada
effort: high
kind: review

# Check the limits for a language server that has stopped reading

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

red sends every change of a file to its language server. If the server is busy, the messages wait in red. The newer Rust red (its diff is at the end of this task, because `rust/red` is older) changed three things, and commit 769961f3 brings them to the port:

- More may wait (64 MB instead of 16), and a text above the limit counts only a quarter of it.
- A new full text of a file replaces the one that still waits, unless something that needs the old text waits after it.
- The server runs in a session of its own.

The port is built differently. `red/lsp/client/state.blood` has two queues, `pending` (before the server is ready, and what comes after it) and `outgoing`. The program service (`red/system/children/`) takes a message or refuses it, and then `client.blocked` is set and the first message stays encoded in `outgoing.encoded`. Nothing in the editor waits for a server, so it gets ten seconds instead of one. That's intended.

Look at `red/lsp/client/{state,launch,backlog_tests,client_tests}.blood` and `red/system/children/{spec,launch,launch_tests}.blood` in that commit, and at the callers in `red/lsp/client/requests.blood` and `red/lsp/manager/`.

Questions:

- Can a server end up with another text than the editor has, or get changes in the wrong order? Think of both queues while the server gets ready, of incremental changes among full ones, of versions, of `didClose` and `didOpen` under the same name, and of a message that's already encoded or partly written.
- Can a request be answered for a text that the server never got?
- Are the counted bytes right after every step, also after a replacement, a failure and a restart? Can they underflow (which ends a Blood program)?
- Can a message wait forever, or a healthy server be given up, for example with one very large file?
- Does a session of its own change how servers are stopped, on macOS and Linux, or what happens to them when red is suspended, ends or crashes?
- Where does the port differ from the Rust below in a way that a user or a server would notice?
- Which case do the tests leave out?

A small test that shows a finding helps. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files. Three tests of recorded sessions in `red/lsp/client/sessions_tests.blood` fail because they come from the older Rust. That's known.

## The newer Rust: the diff of src/lsp/client.rs

```diff
diff --git a/src/lsp/client.rs b/src/lsp/client.rs
index 983f54404..4ead47f81 100644
--- a/src/lsp/client.rs
+++ b/src/lsp/client.rs
@@ -15,7 +15,7 @@ use std::{
     path::{Path, PathBuf},
     process::Stdio,
     sync::{
-        atomic::{AtomicBool, Ordering},
+        atomic::{AtomicBool, AtomicUsize, Ordering},
         Arc, Mutex,
     },
     time::{Duration, Instant},
@@ -49,11 +49,15 @@ const MAX_LSP_HEADER_BYTES: usize = 16 * 1024;
 const MAX_LSP_STDERR_LINE_BYTES: usize = 64 * 1024;
 const MAX_LSP_STDERR_TAIL_LINES: usize = 8;
 pub(crate) const MAX_PENDING_LSP_MESSAGES: usize = 512;
-pub(crate) const MAX_PENDING_LSP_BYTES: usize = 16 * 1024 * 1024;
+/// Room for a server that is busy while somebody types in a file of a few MB, as a server
+/// may want the full text with every change.
+pub(crate) const MAX_PENDING_LSP_BYTES: usize = 64 * 1024 * 1024;
 const DOCUMENT_DIFF_BLOCK_BYTES: usize = 32;
 const SHUTDOWN_RESPONSE_TIMEOUT: Duration = Duration::from_secs(1);
 /// How long a server with a full backlog may take to read one more message.
 const STALLED_SERVER_GRACE: Duration = Duration::from_secs(1);
+/// Few and long enough that the coarse timer of Windows doesn't stretch the whole time.
+const STALLED_SERVER_CHECKS: u32 = 50;
 #[cfg(windows)]
 const PROCESS_EXIT_GRACE: Duration = Duration::from_millis(100);
 #[cfg(not(windows))]
@@ -145,6 +149,34 @@ pub(crate) fn outbound_message_size(message: &OutboundMessage) -> usize {
     }
 }
 
+/// What a message counts in the writer's queue. A single one can fill it, but not overflow it.
+/// Every message is counted here, so this only adds up lengths and doesn't read the text.
+fn queued_size(message: &OutboundMessage) -> usize {
+    fn text_len(value: &Value) -> usize {
+        match value {
+            Value::String(text) => text.len(),
+            Value::Array(values) => values.iter().map(text_len).sum(),
+            Value::Object(values) => values.values().map(text_len).sum(),
+            _ => 0,
+        }
+    }
+    let content = match message {
+        OutboundMessage::Request(request) => Some(&request.params),
+        OutboundMessage::Notification(notification) => Some(&notification.params),
+        OutboundMessage::Response(response) => response.result.as_ref(),
+    };
+    content.map_or(0, text_len).min(MAX_PENDING_LSP_BYTES)
+}
+
+/// What a message counts in the backlog. One above the limit counts a quarter of it, so that
+/// a large document gets through and leaves room for the messages after it.
+fn backlog_size(message: &OutboundMessage) -> usize {
+    match outbound_message_size(message) {
+        bytes if bytes > MAX_PENDING_LSP_BYTES => MAX_PENDING_LSP_BYTES / 4,
+        bytes => bytes,
+    }
+}
+
 fn did_open_params(
     file: &str,
     contents: &str,
@@ -236,11 +268,60 @@ async fn spawn_lsp_process(
         .stderr(Stdio::piped())
         // Closed input is not enough: a server may ignore it until the handshake ends.
         .kill_on_drop(true);
+    // Its own session is also a process group, so what it starts can be ended with it. Without
+    // a terminal, a program that wants a password there fails instead of stopping the group.
+    // SAFETY: `pre_exec` only calls the async-signal-safe `setsid(2)` wrapper.
+    #[cfg(unix)]
+    unsafe {
+        command.pre_exec(|| {
+            nix::unistd::setsid()
+                .map(|_| ())
+                .map_err(std::io::Error::other)
+        });
+    }
 
     Ok(command.spawn()?)
 }
 
+/// Ends a server and what it started, without asking. A server that has ended by itself may
+/// have left a helper running on purpose, so that stays.
+fn kill_lsp_process(child: &mut tokio::process::Child) -> std::io::Result<()> {
+    if child.try_wait()?.is_some() {
+        return Ok(());
+    }
+    // A server that has been waited for has no id, so this can't hit another process.
+    #[cfg(unix)]
+    if let Some(group) = child.id().and_then(|id| i32::try_from(id).ok()) {
+        use nix::{sys::signal, unistd::Pid};
+        let _ = signal::killpg(Pid::from_raw(group), signal::Signal::SIGKILL);
+    }
+    child.start_kill()
+}
+
+/// The document that a notification names.
+fn notified_document(message: &OutboundMessage) -> Option<&str> {
+    let OutboundMessage::Notification(notification) = message else {
+        return None;
+    };
+    notification.params["textDocument"]["uri"].as_str()
+}
+
+/// Whether this change replaces the whole text of its document.
+fn is_full_text_change(message: &OutboundMessage) -> bool {
+    let OutboundMessage::Notification(notification) = message else {
+        return false;
+    };
+    let changes = &notification.params["contentChanges"];
+    notification.method == "textDocument/didChange"
+        && changes
+            .get(0)
+            .is_some_and(|change| change["range"].is_null())
+}
+
 struct LspProcessMonitor {
+    writer: tokio::task::AbortHandle,
+    /// Size of the messages that the writer task has not written yet.
+    queued_bytes: Arc<AtomicUsize>,
     stdout_closed: Arc<AtomicBool>,
     stderr_closed: Arc<AtomicBool>,
     stderr_tail: Arc<Mutex<VecDeque<String>>>,
@@ -362,9 +443,12 @@ impl RealLspClient {
 
         // Sends requests from the editor into LSP's stdin
         let rtx = response_tx.clone();
-        tokio::spawn(async move {
+        let queued_bytes = Arc::new(AtomicUsize::new(0));
+        let queued_bytes_task = Arc::clone(&queued_bytes);
+        let writer = tokio::spawn(async move {
             let mut stdin = BufWriter::new(stdin);
             while let Some(message) = request_rx.recv().await {
+                let bytes = queued_size(&message);
                 match message {
                     OutboundMessage::Request(req) => {
                         if let Err(err) = lsp_send_request(&mut stdin, &req).await {
@@ -382,8 +466,10 @@ impl RealLspClient {
                         }
                     }
                 }
+                queued_bytes_task.fetch_sub(bytes, Ordering::AcqRel);
             }
-        });
+        })
+        .abort_handle();
 
         // Sends responses from LSP's stdout to the editor
         let rtx = response_tx.clone();
@@ -479,6 +565,8 @@ impl RealLspClient {
             server_capabilities: None,
             child: Some(child),
             process_monitor: Some(LspProcessMonitor {
+                writer,
+                queued_bytes,
                 stdout_closed,
                 stderr_closed,
                 stderr_tail,
@@ -753,6 +841,15 @@ impl RealLspClient {
             );
         self.pending_message_bytes = 0;
         self.pending_diagnostics.clear();
+        // Nothing talks to the process from here on. Free what waits for it, and end it.
+        if let Some(monitor) = &self.process_monitor {
+            monitor.writer.abort();
+        }
+        if let Some(mut child) = self.child.take() {
+            if let Err(error) = kill_lsp_process(&mut child) {
+                log!("[lsp] could not end {}: {error}", self.config.command);
+            }
+        }
     }
 
     pub(super) fn stderr_watch(&self) -> Option<std::sync::MutexGuard<'_, StderrWatch>> {
@@ -772,7 +869,8 @@ impl RealLspClient {
         }
         // A server that no longer reads can't be asked to shut down.
         if let Some(mut child) = self.child.take() {
-            if let Err(error) = child.kill().await {
+            let ended = kill_lsp_process(&mut child);
+            if let Err(error) = ended.and(child.wait().await) {
                 log!("[lsp] could not end {}: {error}", self.config.command);
             }
         }
@@ -846,19 +944,14 @@ impl RealLspClient {
             )));
         }
 
-        let bytes = outbound_message_size(&message);
-        let total = self.pending_message_bytes.saturating_add(bytes);
-        if self.pending_messages.len() >= MAX_PENDING_LSP_MESSAGES || total > MAX_PENDING_LSP_BYTES
-        {
+        let bytes = backlog_size(&message);
+        if self.push_to_backlog(message, bytes).is_err() {
             let error = LspError::ProtocolError(format!(
                 "language server did not initialize before its pending queue exceeded {MAX_PENDING_LSP_MESSAGES} messages or {MAX_PENDING_LSP_BYTES} bytes"
             ));
             self.fail_server(error.to_string());
             return Err(error);
         }
-
-        self.pending_message_bytes = total;
-        self.pending_messages.push(message);
         Ok(())
     }
 
@@ -870,7 +963,7 @@ impl RealLspClient {
         let message = if self.initialized && !self.pending_messages.is_empty() {
             message
         } else {
-            match self.request_tx.try_send(message) {
+            match self.try_queue(message) {
                 Ok(()) => return Ok(()),
                 Err(TrySendError::Full(message)) => message,
                 Err(TrySendError::Closed(message)) => {
@@ -878,49 +971,109 @@ impl RealLspClient {
                 }
             }
         };
-        let bytes = outbound_message_size(&message);
-        if self.initialized && self.backlog_is_full(bytes) {
-            // A burst can outrun a healthy server, so let it catch up once.
-            let has_room = tokio::time::timeout(STALLED_SERVER_GRACE, self.request_tx.reserve())
-                .await
-                .is_ok_and(|permit| permit.is_ok());
-            if has_room {
-                self.flush_backlog();
+        // A burst can outrun a healthy server, so let it catch up once. Counting the waits
+        // leaves out the time that Red was suspended.
+        let bytes = backlog_size(&message);
+        let mut unsent = message;
+        for _ in 0..STALLED_SERVER_CHECKS {
+            if !self.initialized {
+                break;
+            }
+            match self.push_to_backlog(unsent, bytes) {
+                Ok(()) => return Ok(()),
+                Err(message) => unsent = message,
+            }
+            tokio::time::sleep(STALLED_SERVER_GRACE / STALLED_SERVER_CHECKS).await;
+            self.flush_backlog();
+        }
+        self.report_stalled_server();
+        Ok(())
+    }
+
+    /// Queues a message for the writer task. One message may exceed the limit, so that a
+    /// large document still gets through.
+    fn try_queue(&self, message: OutboundMessage) -> Result<(), TrySendError<OutboundMessage>> {
+        if self.queue_is_full() {
+            return Err(TrySendError::Full(message));
+        }
+        let Some(monitor) = &self.process_monitor else {
+            return self.request_tx.try_send(message);
+        };
+        let bytes = queued_size(&message);
+        monitor.queued_bytes.fetch_add(bytes, Ordering::AcqRel);
+        self.request_tx.try_send(message).inspect_err(|_| {
+            monitor.queued_bytes.fetch_sub(bytes, Ordering::AcqRel);
+        })
+    }
+
+    fn queue_is_full(&self) -> bool {
+        let no_slot = self.request_tx.capacity() == 0 && !self.request_tx.is_closed();
+        no_slot
+            || self.process_monitor.as_ref().is_some_and(|monitor| {
+                monitor.queued_bytes.load(Ordering::Acquire) >= MAX_PENDING_LSP_BYTES
+            })
+    }
+
+    /// Returns the message if the backlog has no room for its `bytes`.
+    fn push_to_backlog(
+        &mut self,
+        message: OutboundMessage,
+        bytes: usize,
+    ) -> Result<(), OutboundMessage> {
+        if let Some(index) = self.replaced_change(&message) {
+            let old = backlog_size(&self.pending_messages[index]);
+            let total = self.pending_message_bytes.saturating_sub(old) + bytes;
+            if total <= MAX_PENDING_LSP_BYTES {
+                self.pending_messages[index] = message;
+                self.pending_message_bytes = total;
+                return Ok(());
             }
         }
-        if !self.initialized || self.backlog_is_full(bytes) {
-            self.report_stalled_server();
-            return Ok(());
+        if self.pending_messages.len() >= MAX_PENDING_LSP_MESSAGES
+            || self.pending_message_bytes + bytes > MAX_PENDING_LSP_BYTES
+        {
+            return Err(message);
         }
-        self.pending_message_bytes = self.pending_message_bytes.saturating_add(bytes);
+        self.pending_message_bytes += bytes;
         self.pending_messages.push(message);
         Ok(())
     }
 
-    fn backlog_is_full(&self, bytes: usize) -> bool {
-        self.pending_messages.len() >= MAX_PENDING_LSP_MESSAGES
-            || (!self.pending_messages.is_empty()
-                && self.pending_message_bytes.saturating_add(bytes) > MAX_PENDING_LSP_BYTES)
+    /// The waiting change that a new full text makes unnecessary. Only notifications about
+    /// other documents may wait after it. A save needs the text before it, and so does any
+    /// request, as its answer can depend on more than its own document.
+    fn replaced_change(&self, message: &OutboundMessage) -> Option<usize> {
+        if !is_full_text_change(message) {
+            return None;
+        }
+        let uri = notified_document(message)?;
+        let last = self
+            .pending_messages
+            .iter()
+            .rposition(|waiting| notified_document(waiting).is_none_or(|other| other == uri))?;
+        is_full_text_change(&self.pending_messages[last]).then_some(last)
     }
 
     /// Moves as much of the backlog to the writer task as it has room for.
     fn flush_backlog(&mut self) {
-        if !self.initialized || self.pending_messages.is_empty() {
+        if !self.initialized || self.pending_messages.is_empty() || self.queue_is_full() {
             return;
         }
         let mut waiting = std::mem::take(&mut self.pending_messages).into_iter();
-        while waiting.len() > 0 {
-            let Ok(permit) = self.request_tx.try_reserve() else {
-                break;
-            };
-            if let Some(message) = waiting.next() {
-                self.pending_message_bytes = self
-                    .pending_message_bytes
-                    .saturating_sub(outbound_message_size(&message));
-                permit.send(message);
+        let mut unsent = None;
+        for message in waiting.by_ref() {
+            let bytes = backlog_size(&message);
+            match self.try_queue(message) {
+                Ok(()) => {
+                    self.pending_message_bytes = self.pending_message_bytes.saturating_sub(bytes);
+                }
+                Err(TrySendError::Full(message) | TrySendError::Closed(message)) => {
+                    unsent = Some(message);
+                    break;
+                }
             }
         }
-        self.pending_messages = waiting.collect();
+        self.pending_messages = unsent.into_iter().chain(waiting).collect();
     }
 
     /// A request that timed out in the backlog has its answer already.
@@ -932,7 +1085,7 @@ impl RealLspClient {
             let message = self.pending_messages.remove(index);
             self.pending_message_bytes = self
                 .pending_message_bytes
-                .saturating_sub(outbound_message_size(&message));
+                .saturating_sub(backlog_size(&message));
         }
     }
 
@@ -1589,7 +1742,8 @@ impl LspClient for RealLspClient {
                 }
                 Ok(Some((msg, None)))
             }
-            Err(TryRecvError::Empty) => {
+            // The channel closes once a server that failed has been ended.
+            Err(closed) if closed == TryRecvError::Empty || self.initialize_failed => {
                 if let Some(error) = self.poll_process_failure() {
                     self.fail_server(error.to_string());
                     return Ok(Some((InboundMessage::ProcessingError(error), None)));
@@ -1928,40 +2082,7 @@ impl LspClient for RealLspClient {
 
     async fn shutdown(&mut self) -> Result<(), LspError> {
         if self.initialize_failed {
-            let Some(mut child) = self.child.take() else {
-                return Ok(());
-            };
-            match child.try_wait() {
-                Ok(Some(status)) => {
-                    log!(
-                        "[lsp] {} was already stopped during shutdown: {}",
-                        self.config.command,
-                        status
-                    );
-                }
-                Ok(None) => {
-                    log!(
-                        "[lsp] terminating unavailable language server: {}",
-                        self.config.command
-                    );
-                    if let Err(error) = child.start_kill() {
-                        log!(
-                            "[lsp] failed to terminate {}: {}",
-                            self.config.command,
-                            error
-                        );
-                    } else if let Err(error) = child.wait().await {
-                        log!("[lsp] error reaping {}: {}", self.config.command, error);
-                    }
-                }
-                Err(error) => {
-                    log!(
-                        "[lsp] failed to query {} during shutdown: {}",
-                        self.config.command,
-                        error
-                    );
-                }
-            }
+            // The process has ended already.
             return Ok(());
         }
 
@@ -2022,7 +2143,7 @@ impl LspClient for RealLspClient {
                     self.config.command,
                     PROCESS_EXIT_GRACE
                 );
-                match child.start_kill() {
+                match kill_lsp_process(&mut child) {
                     Ok(()) => {
                         if let Err(error) = child.wait().await {
                             log!("[lsp] error reaping {}: {}", self.config.command, error);
@@ -2267,12 +2388,15 @@ mod test {
         let mut client = running_shell_server("exec sleep 60").await;
         let text = "x".repeat(4096);
 
-        let (request, failure) = tokio::time::timeout(Duration::from_secs(20), async {
-            let request = client
-                .send_request("textDocument/hover", json!({}), false)
-                .await
-                .unwrap();
-            for _ in 0..2_000 {
+        let (requests, failure) = tokio::time::timeout(Duration::from_secs(20), async {
+            let mut requests = Vec::new();
+            // A request between the texts keeps them from being merged.
+            while !client.initialize_failed {
+                let request = client
+                    .send_request("textDocument/hover", json!({}), false)
+                    .await
+                    .unwrap();
+                requests.push(request);
                 client
                     .did_change("/tmp/stuck.rs", text.clone())
                     .await
@@ -2283,8 +2407,9 @@ mod test {
                 match client.recv_response().await.unwrap() {
                     Some((InboundMessage::RequestError { id, .. }, _)) => request_failures.push(id),
                     Some((InboundMessage::ProcessingError(error), _)) => {
-                        assert_eq!(request_failures, [request]);
-                        break (request, error.to_string());
+                        request_failures.sort_unstable();
+                        assert_eq!(request_failures, requests);
+                        break (requests, error.to_string());
                     }
                     _ => {}
                 }
@@ -2296,7 +2421,7 @@ mod test {
             failure.contains("sleep 60 stopped reading messages"),
             "{failure}"
         );
-        assert!(!client.owns_request(request));
+        assert!(!requests.iter().any(|request| client.owns_request(*request)));
         assert_eq!(client.server_status_for_file("/tmp/stuck.rs"), "failed");
         assert!(client.recv_response().await.unwrap().is_none());
 
@@ -2306,6 +2431,286 @@ mod test {
             .unwrap();
     }
 
+    #[cfg(unix)]
+    fn process_exists(pid: i32) -> bool {
+        nix::sys::signal::kill(nix::unistd::Pid::from_raw(pid), None).is_ok()
+    }
+
+    /// The process whose id a server writes to this file.
+    #[cfg(unix)]
+    async fn started_process(pid_file: &Path) -> i32 {
+        tokio::time::timeout(Duration::from_secs(20), async {
+            loop {
+                let pid = std::fs::read_to_string(pid_file).unwrap_or_default();
+                if let Some(Ok(pid)) = pid.strip_suffix('\n').map(str::parse) {
+                    break pid;
+                }
+                tokio::time::sleep(Duration::from_millis(5)).await;
+            }
+        })
+        .await
+        .unwrap()
+    }
+
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn a_stuck_server_with_a_large_file_is_ended_and_its_messages_are_freed() {
+        let dir = tempfile::tempdir().unwrap();
+        let pid_file = dir.path().join("pid");
+        let script = format!("sleep 60 & echo $! > '{}'; wait", pid_file.display());
+        let mut client = running_shell_server(&script).await;
+        let server = client.child.as_ref().unwrap().id().unwrap() as i32;
+        let text = "x".repeat(3 * 1024 * 1024);
+        let started = started_process(&pid_file).await;
+        let session = nix::unistd::getsid(Some(nix::unistd::Pid::from_raw(started)));
+        assert_eq!(session.unwrap().as_raw(), server);
+
+        let queued = Arc::clone(&client.process_monitor.as_ref().unwrap().queued_bytes);
+        // The queue may be one text above its limit.
+        let limit = 2 * MAX_PENDING_LSP_BYTES + text.len();
+        tokio::time::timeout(Duration::from_secs(60), async {
+            while !client.initialize_failed {
+                client
+                    .did_change("/tmp/stuck.rs", text.clone())
+                    .await
+                    .unwrap();
+                let _ = client
+                    .send_request("textDocument/hover", json!({}), false)
+                    .await;
+                let waiting = queued.load(Ordering::Acquire) + client.pending_message_bytes;
+                assert!(waiting <= limit, "{waiting}");
+            }
+            while process_exists(server) || process_exists(started) {
+                tokio::time::sleep(Duration::from_millis(5)).await;
+            }
+            // The writer task owns the messages that were left.
+            client.request_tx.closed().await;
+            while !client.response_rx.is_closed() {
+                tokio::time::sleep(Duration::from_millis(5)).await;
+            }
+        })
+        .await
+        .expect("the server, what it started and its messages must go");
+        assert!(client.pending_messages.is_empty());
+        let mut errors = Vec::new();
+        while let Some((message, _)) = client.recv_response().await.unwrap() {
+            match message {
+                InboundMessage::ProcessingError(error) => errors.push(error.to_string()),
+                InboundMessage::RequestError { .. } => {}
+                _ => panic!("the server never answers"),
+            }
+        }
+        assert_eq!(errors.len(), 1, "{errors:?}");
+        assert!(errors[0].contains("stopped reading messages"), "{errors:?}");
+        client.end().await;
+    }
+
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn a_server_that_ends_by_itself_leaves_its_helper_running() {
+        let dir = tempfile::tempdir().unwrap();
+        let pid_file = dir.path().join("pid");
+        // Ends as soon as Red asks it to shut down.
+        let script = format!(
+            "sleep 60 >/dev/null 2>&1 & echo $! > '{}'; head -c 20 >/dev/null",
+            pid_file.display()
+        );
+        let mut client = running_shell_server(&script).await;
+        let server = client.child.as_ref().unwrap().id().unwrap() as i32;
+        let helper = started_process(&pid_file).await;
+
+        client.end().await;
+        assert!(!process_exists(server));
+        assert!(process_exists(helper));
+        let helper = nix::unistd::Pid::from_raw(helper);
+        nix::sys::signal::kill(helper, nix::sys::signal::Signal::SIGKILL).unwrap();
+    }
+
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn a_busy_server_gets_everything_once_it_reads_again() {
+        let dir = tempfile::tempdir().unwrap();
+        let output = dir.path().join("output");
+        // Busy for longer than the editor is ready to wait.
+        let script = format!("sleep 2; cat > '{}'", output.display());
+        let mut client = running_shell_server(&script).await;
+        let mut requests = Vec::new();
+        let size = 512 * 1024;
+        for version in 0..30 {
+            let text = format!("{version:03}{}", "x".repeat(size));
+            client.did_change("/tmp/busy.rs", text).await.unwrap();
+            let params = json!({ "after": version });
+            requests.push(
+                client
+                    .send_request("textDocument/hover", params, false)
+                    .await
+                    .unwrap(),
+            );
+        }
+        let last = format!("\"id\":{},", requests[29]);
+        let received = tokio::time::timeout(Duration::from_secs(60), async {
+            loop {
+                assert!(client.recv_response().await.unwrap().is_none());
+                // Read the file only once it can hold all the texts.
+                let length = std::fs::metadata(&output).map_or(0, |file| file.len());
+                if length > 30 * size as u64 {
+                    let received = std::fs::read_to_string(&output).unwrap();
+                    if received.contains(&last) {
+                        break received;
+                    }
+                }
+                tokio::time::sleep(Duration::from_millis(50)).await;
+            }
+        })
+        .await
+        .unwrap();
+        assert!(!client.initialize_failed);
+        for id in requests {
+            assert!(received.contains(&format!("\"id\":{id},")), "{id}");
+        }
+        let texts = received
+            .match_indices("\"text\":\"")
+            .map(|(at, start)| &received[at + start.len()..][..3])
+            .collect::<Vec<_>>();
+        // Every request met the text that it was made for.
+        assert_eq!(texts.len(), 30);
+        for (version, text) in texts.iter().enumerate() {
+            assert_eq!(*text, format!("{version:03}"));
+        }
+        client.fail_server("done");
+    }
+
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn full_texts_of_many_documents_stay_within_the_limit() {
+        let mut client = running_shell_server("exec sleep 60").await;
+        let text = "x".repeat(1024 * 1024);
+        let mut most = 0;
+        for document in 0..200 {
+            let file = format!("/tmp/{document}.rs");
+            client.did_change(&file, text.clone()).await.unwrap();
+            if client.initialize_failed {
+                break;
+            }
+            most = client.pending_message_bytes.max(most);
+        }
+        assert!(client.initialize_failed);
+        assert!(most > MAX_PENDING_LSP_BYTES / 2 && most <= MAX_PENDING_LSP_BYTES);
+    }
+
+    #[tokio::test]
+    async fn a_full_text_replaces_the_one_before_it_if_nothing_needs_that() {
+        let (request_tx, _requests) = mpsc::channel(1);
+        let (_responses, response_rx) = mpsc::channel(1);
+        let config = default_language_servers().remove("rust").unwrap();
+        let root = std::env::current_dir().unwrap();
+        let mut client = RealLspClient::with_test_channels(request_tx, response_rx, config, root);
+        client.initialized = false;
+        let file = "/tmp/reopened.rs";
+        let text = |name: &str| name.repeat(5 * 1024 * 1024);
+        client.did_change(file, text("a")).await.unwrap();
+        client.did_close(file).await.unwrap();
+        client.did_open(file, &text("b")).await.unwrap();
+        client.did_change(file, text("c")).await.unwrap();
+        client
+            .did_change("/tmp/other.rs", "other".into())
+            .await
+            .unwrap();
+        client.did_change(file, text("d")).await.unwrap();
+        let params = json!({ "textDocument": { "uri": file_uri(file).unwrap() } });
+        client
+            .send_request("textDocument/formatting", params, false)
+            .await
+            .unwrap();
+        client.did_change(file, text("e")).await.unwrap();
+        client.did_save(file, "").await.unwrap();
+        client.did_change(file, text("f")).await.unwrap();
+        client.did_change(file, text("g")).await.unwrap();
+        let params = json!({ "textDocument": { "uri": file_uri("/tmp/other.rs").unwrap() } });
+        client
+            .send_request("textDocument/references", params, false)
+            .await
+            .unwrap();
+        client.did_change(file, text("h")).await.unwrap();
+
+        let sent = client
+            .pending_messages
+            .iter()
+            .map(|message| {
+                let (method, params) = match message {
+                    OutboundMessage::Notification(message) => (&message.method, &message.params),
+                    OutboundMessage::Request(message) => (&message.method, &message.params),
+                    OutboundMessage::Response(_) => panic!("expected no response"),
+                };
+                let text = params["contentChanges"][0]["text"]
+                    .as_str()
+                    .or(params["textDocument"]["text"].as_str());
+                let start = text.map_or("", |text| &text[..1]);
+                (method.trim_start_matches("textDocument/"), start)
+            })
+            .collect::<Vec<_>>();
+        assert_eq!(
+            sent,
+            [
+                ("didChange", "a"),
+                ("didClose", ""),
+                ("didOpen", "b"),
+                ("didChange", "d"),
+                ("didChange", "o"),
+                ("formatting", ""),
+                ("didChange", "e"),
+                ("didSave", ""),
+                ("didChange", "g"),
+                ("references", ""),
+                ("didChange", "h"),
+            ]
+        );
+        let sizes: usize = client.pending_messages.iter().map(backlog_size).sum();
+        assert_eq!(client.pending_message_bytes, sizes);
+    }
+
+    #[cfg(unix)]
+    #[tokio::test]
+    async fn a_document_above_the_limit_gets_through() {
+        let dir = tempfile::tempdir().unwrap();
+        let output = dir.path().join("output");
+        let mut client = running_shell_server(&format!("cat > '{}'", output.display())).await;
+        client.initialized = false;
+        let text = "x".repeat(MAX_PENDING_LSP_BYTES + 1);
+        client.did_open("/tmp/large.rs", &text).await.unwrap();
+        client
+            .send_notification("before", json!({}), false)
+            .await
+            .unwrap();
+        client.initialized = true;
+        client
+            .did_change("/tmp/large.rs", text.clone())
+            .await
+            .unwrap();
+        client
+            .send_notification("after", json!({}), false)
+            .await
+            .unwrap();
+        tokio::time::timeout(Duration::from_secs(60), async {
+            loop {
+                assert!(client.recv_response().await.unwrap().is_none());
+                let length = std::fs::metadata(&output).map_or(0, |file| file.len());
+                if length > 2 * text.len() as u64 {
+                    let received = std::fs::read_to_string(&output).unwrap();
+                    if received.contains("\"after\"") {
+                        assert!(received.contains("\"before\""));
+                        break;
+                    }
+                }
+                tokio::time::sleep(Duration::from_millis(50)).await;
+            }
+        })
+        .await
+        .unwrap();
+        assert!(!client.initialize_failed);
+        client.fail_server("done");
+    }
+
     #[cfg(unix)]
     #[tokio::test]
     async fn a_request_that_times_out_in_the_backlog_fails_once() {
@@ -3321,7 +3726,7 @@ mod test {
         let error = client
             .send_notification(
                 "textDocument/didChange",
-                json!({ "text": "x".repeat(MAX_PENDING_LSP_BYTES) }),
+                json!({ "text": "x".repeat(MAX_PENDING_LSP_BYTES - 100) }),
                 false,
             )
             .await
```
