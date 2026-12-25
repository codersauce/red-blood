model: ada
effort: high
kind: review

# Check that red only reads files and repositories on this computer by itself

red is a text editor. This project translates it from Rust to Blood. This is an ordinary code review for correctness.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

A path such as `//host/share` can name a place on another computer. The newer Rust red no longer touches such a place on its own, for example for a preview, a picture in a document, or a `.git` file that points there. It does so only when the user opens it. The diff is at the end of this task, because `rust/red` is older. Commit 90356d8e brings the change to the port. The rules are in `red/local_paths/`, and the commit shows every place that uses them.

Left out on purpose: everything under `src/editor/guide/` (that feature isn't ported yet), and `src/ui/pictures.rs` with its tests (it comes with another job).

Questions:

- Is there a place in the Rust diff that the port misses, or where it asks in another order, so that it touches the path (stat, open, resolve, list, or starting Git) before it knows that the path is local?
- Does another place in the port do the same thing, which the Rust reaches through a function that the diff changes?
- Do `local_path`, `plain_path`, `git_directory`, `git_common_directory`, `git_stays_local` and `is_local_checkout` answer as in Rust for every input? Think of bytes that aren't UTF-8, empty files, links, relative paths, `..`, a missing or unreadable `commondir`, and nested checkouts.
- The walks (`red/search/`, `red/system/workspace_paths/`, `red/syntax/explore/index/`): do they list and enter the same folders as Rust, with and without ignored files shown, serial and parallel? Can a refused folder show up as a file, or stop the walk?
- Does anything get slower that a user would notice in a large local project?
- Which case do the tests leave out?

A small test that shows a finding helps. Reply with the findings, the most serious first, each with the file and line, what a user would notice, and the repair. Leave out matters of taste, and don't change any files.

## The newer Rust: the diff of src

```diff
diff --git a/src/agent_tools/dispatch.rs b/src/agent_tools/dispatch.rs
index b750f9413..550c945fd 100644
--- a/src/agent_tools/dispatch.rs
+++ b/src/agent_tools/dispatch.rs
@@ -232,14 +232,11 @@ fn list_file_paths(
     let mut entries = 0_usize;
     let started = Instant::now();
     let mut truncated = false;
-    for entry in WalkBuilder::new(root)
-        .follow_links(false)
-        .hidden(false)
-        .filter_entry(|entry| {
-            !crate::workspace_access::is_vcs_metadata_path(Path::new(entry.file_name()))
-        })
-        .build()
-    {
+    let mut builder = WalkBuilder::new(root);
+    builder.follow_links(false).hidden(false);
+    for entry in crate::local_walk::walk(builder, root, true, |entry| {
+        !crate::workspace_access::is_vcs_metadata_path(Path::new(entry.file_name()))
+    }) {
         if cancelled.load(Ordering::Relaxed) {
             anyhow::bail!("agent turn was cancelled");
         }
diff --git a/src/buffer/directory.rs b/src/buffer/directory.rs
index 1e376ab67..2d1ce5c5e 100644
--- a/src/buffer/directory.rs
+++ b/src/buffer/directory.rs
@@ -44,22 +44,18 @@ pub(crate) fn scan(
 
     let mut builder = ignore::WalkBuilder::new(scan_path);
     builder
-        .max_depth(Some(1))
         .hidden(false)
         .ignore(filtered)
         .git_ignore(filtered)
         .git_global(filtered)
-        .git_exclude(filtered)
-        .follow_links(false)
-        .filter_entry(move |entry| {
-            !filtered
-                || entry.depth() == 0
-                || !matches!(entry.file_name().to_str(), Some(".git" | ".bare"))
-        });
+        .follow_links(false);
+    let listed = crate::local_walk::list(builder, scan_path, filtered, move |entry| {
+        !filtered || !matches!(entry.file_name().to_str(), Some(".git" | ".bare"))
+    });
 
     let mut entries = Vec::new();
     let mut scan_error = None;
-    for result in builder.build() {
+    for result in listed {
         let entry = match result {
             Ok(entry) if entry.depth() > 0 => entry,
             Ok(_) => continue,
@@ -127,4 +123,24 @@ mod tests {
             }])
         );
     }
+
+    #[test]
+    fn a_listing_uses_the_excludes_of_a_local_repository() {
+        let folder = tempfile::tempdir().unwrap();
+        let folder = folder.path().canonicalize().unwrap();
+        let (checkout, git) = (folder.join("checkout"), folder.join("git"));
+        std::fs::create_dir(&checkout).unwrap();
+        std::fs::create_dir_all(git.join("info")).unwrap();
+        std::fs::write(git.join("commondir"), ".\n").unwrap();
+        std::fs::write(git.join("info/exclude"), "excluded\n").unwrap();
+        std::fs::write(checkout.join("excluded"), "").unwrap();
+        // `//tmp/x` is the same place here, written like a share.
+        for (slash, listed) in [("", 0), ("/", 1)] {
+            let pointer = format!("gitdir: {slash}{}\n", git.display());
+            std::fs::write(checkout.join(".git"), pointer).unwrap();
+            let (entries, error) = scan(&checkout, &checkout, true);
+            assert!(error.is_none(), "{error:?}");
+            assert_eq!(entries.len(), listed, "{entries:?}");
+        }
+    }
 }
diff --git a/src/editor.rs b/src/editor.rs
index 8ea4c0970..27e908c94 100644
--- a/src/editor.rs
+++ b/src/editor.rs
@@ -98,6 +98,7 @@ mod pack_tools;
 mod package_actions;
 mod rust_analyzer_recovery;
 mod server_setup;
+use crate::local_paths::local_path;
 use crate::perf;
 use crate::workspace_access::{
     agent_context_path_is_ignored, agent_context_path_is_sensitive, ensure_agent_writable_path,
@@ -266,8 +267,8 @@ use crate::{
         TextPosition, TextRange,
     },
     utils::{
-        expand_user_path, get_workspace_path, git_checkout_root, normalized_file_path,
-        same_file_path, FileIdentities,
+        expand_user_path, get_workspace_path, git_checkout_root, git_common_directory,
+        git_directory, git_stays_local, normalized_file_path, same_file_path, FileIdentities,
     },
     whats_new::ReleaseNotes,
     window::{
@@ -30862,7 +30863,9 @@ async fn git_status_output(
 fn git_status_root(path: &str) -> Option<String> {
     let search_dir = git_search_dir(path);
     let directory = Path::new(&search_dir).canonicalize().ok()?;
-    git_checkout_root(&directory).map(|root| root.to_string_lossy().into_owned())
+    git_checkout_root(&directory)
+        .filter(|root| git_stays_local(root))
+        .map(|root| root.to_string_lossy().into_owned())
 }
 
 fn git_status_payload(root: &str, output: std::process::Output) -> Value {
@@ -30968,18 +30971,8 @@ fn git_status_fingerprint(root: &Path) -> Option<u64> {
         }
     }
 
-    let marker = root.join(".git");
-    let git_directory = if marker.is_dir() {
-        marker
-    } else {
-        let pointer = fs::read_to_string(&marker).ok()?;
-        let target = pointer.trim().strip_prefix("gitdir:")?.trim();
-        root.join(target).canonicalize().ok()?
-    };
-    let common_directory = fs::read_to_string(git_directory.join("commondir"))
-        .ok()
-        .map(|target| git_directory.join(target.trim()))
-        .unwrap_or_else(|| git_directory.clone());
+    let git_directory = git_directory(root)?.canonicalize().ok()?;
+    let common_directory = git_common_directory(&git_directory)?;
     for path in [
         git_directory.join("index"),
         git_directory.join("HEAD"),
@@ -30997,7 +30990,7 @@ fn git_status_fingerprint(root: &Path) -> Option<u64> {
     if let Ok(head) = fs::read_to_string(git_directory.join("HEAD")) {
         head.hash(&mut hasher);
         if let Some(reference) = head.trim().strip_prefix("ref: ") {
-            let reference = common_directory.join(reference);
+            let reference = local_path(Path::new(reference), &common_directory)?;
             if let Ok(metadata) = fs::symlink_metadata(reference) {
                 hash_git_status_metadata(&metadata, &mut hasher);
             }
diff --git a/src/editor/agent_plugins.rs b/src/editor/agent_plugins.rs
index b9162641c..7f9985ce1 100644
--- a/src/editor/agent_plugins.rs
+++ b/src/editor/agent_plugins.rs
@@ -5,6 +5,7 @@ use super::{
 use crate::{
     agent_tools::{EditorToolCall, EditorToolRequest, PendingEditorTool},
     plugin::author::{self, Job},
+    workspace_access::resolve_agent_file_or_directory,
 };
 use anyhow::{bail, ensure, Context, Result};
 use serde_json::{json, Value};
@@ -110,8 +111,7 @@ impl Editor {
                 }))
             }
             EditorToolCall::PluginCheck { path, tests } => {
-                let resolved =
-                    resolve_agent_tool_path_kind(&root, path, root.join(path).is_dir(), sensitive)?;
+                let resolved = resolve_agent_file_or_directory(&root, path, sensitive)?;
                 ensure!(
                     resolved.is_dir() || is_source(&resolved),
                     "expected a Lua file or package directory"
diff --git a/src/editor/felix/navigation.rs b/src/editor/felix/navigation.rs
index 8018dd919..6a6b5308d 100644
--- a/src/editor/felix/navigation.rs
+++ b/src/editor/felix/navigation.rs
@@ -294,6 +294,9 @@ async fn felix_git_hunks(file: &str, rope: ropey::Rope) -> Option<Vec<crate::edi
         .ok()?;
     let parent = path.parent()?;
     let name = path.file_name()?.to_str()?;
+    if !crate::utils::git_stays_local(parent) {
+        return None;
+    }
     let mut cmd = tokio::process::Command::new("git");
     cmd.current_dir(parent)
         .args(["cat-file", "--filters", &format!("HEAD:./{name}")]);
diff --git a/src/editor/markdown_images.rs b/src/editor/markdown_images.rs
index 28f723d2d..589549b40 100644
--- a/src/editor/markdown_images.rs
+++ b/src/editor/markdown_images.rs
@@ -476,9 +476,11 @@ fn parse_document(contents: &str, base: &Path) -> BTreeMap<usize, ImageRef> {
                 break;
             };
             if let ImageSource::File(path) = &image.source {
-                if !path.is_absolute() {
-                    image.source = ImageSource::File(base.join(path));
-                }
+                // Any other than a local file stays as it is written.
+                let Some(path) = crate::local_paths::local_path(path, base) else {
+                    continue;
+                };
+                image.source = ImageSource::File(path);
             }
             images.insert(index, image);
         }
@@ -769,6 +771,47 @@ mod tests {
         assert!(parse_image_line("```").is_none());
     }
 
+    #[test]
+    fn a_document_shows_local_pictures() {
+        let base = Path::new("docs");
+        for line in [
+            r"![x](//host.example/share/a.png)",
+            r"![x](\\host.example\share\a.png)",
+            r"![x](/\host.example/share/a.png)",
+            r"![x](\/host.example/share/a.png)",
+            r"![x](</%5Chost.example/share/a.png>)",
+            r"![x](\\?\UNC\host.example\share\a.png)",
+            r"![x](\??\UNC\host.example\share\a.png)",
+            r"![x](file:////host.example/share/a.png)",
+            r"![x](file:///%5Chost.example/share/a.png)",
+            r#"<img src="//host.example/share/a.png">"#,
+            r"<img src=\\host.example\share\a.png>",
+            r#"<p><img src="/\host.example/share/a.png"></p>"#,
+        ] {
+            assert!(parse_document(line, base).is_empty(), "{line}");
+        }
+        let own = parse_document("![x](a.png)\n\n![x](../b.png)", base);
+        let own: Vec<_> = own.into_values().map(|image| image.source).collect();
+        assert_eq!(
+            own,
+            ["docs/a.png", "docs/../b.png"].map(|file| ImageSource::File(file.into()))
+        );
+    }
+
+    #[cfg(windows)]
+    #[test]
+    fn a_document_on_a_share_shows_the_pictures_of_that_share() {
+        let base = Path::new(r"\\host.example\share\docs");
+        let document = "![x](a.png)\n\n![x](//HOST.example/share/b.png)\n\n\
+                        ![x](//host.example/other/c.png)\n\n![x](//other.example/share/d.png)";
+        let own = parse_document(document, base);
+        let own: Vec<_> = own.into_values().map(|image| image.source).collect();
+        assert_eq!(
+            own,
+            [base.join("a.png"), "//HOST.example/share/b.png".into()].map(ImageSource::File)
+        );
+    }
+
     #[test]
     fn html_img_lines_read_quoted_and_unquoted_attributes() {
         let quoted = parse_image_line(
diff --git a/src/editor/markdown_links.rs b/src/editor/markdown_links.rs
index 6b201e9aa..e595062c8 100644
--- a/src/editor/markdown_links.rs
+++ b/src/editor/markdown_links.rs
@@ -11,7 +11,8 @@ use super::{render_buffer::RenderBuffer, Action, Editor, Mode, Runtime};
 use crate::{
     buffer::{Buffer, BufferId},
     config::MarkdownLinkSplitFocus,
-    utils::normalized_file_path,
+    local_paths::local_path,
+    utils::{expand_user_path, get_workspace_path, normalized_file_path},
     window::{JumpList, WindowId},
 };
 
@@ -288,13 +289,24 @@ impl Editor {
         }
     }
 
-    /// Whether the link under the cursor opens another program, such as the browser.
-    pub(super) fn link_leaves_editor(&self) -> bool {
-        self.prepare_markdown_link()
-            .is_ok_and(|link| matches!(link.destination, PreparedDestination::External(_)))
+    /// Where the link under the cursor leads, if that is out of the editor or to another
+    /// computer. The text of the link is enough to tell.
+    pub(super) fn link_leads_away(&self) -> Option<&'static str> {
+        let path = match self.markdown_link_target().ok()? {
+            Target::External(_) => return Some("This link opens outside of red."),
+            Target::Local { path, .. } => expand_user_path(&path).ok()?,
+        };
+        let document = self.current_buffer().file.as_deref();
+        let document = document.and_then(|file| normalized_file_path(file).ok());
+        let base = document.as_deref().and_then(Path::parent);
+        let base = base.map_or_else(get_workspace_path, Path::to_path_buf);
+        local_path(&path, &base)
+            .is_none()
+            .then_some("This link leads to another computer.")
     }
 
-    fn prepare_markdown_link(&self) -> anyhow::Result<PreparedLink> {
+    /// What the link under the cursor names.
+    fn markdown_link_target(&self) -> anyhow::Result<Target> {
         if self.mode != Mode::Normal {
             bail!("Follow link is available in Normal mode");
         }
@@ -308,7 +320,12 @@ impl Editor {
         let document = self.current_buffer();
         let byte = document.position_to_byte_idx(self.cursor_text_position());
         let index = self.markdown_link_index(document)?;
-        let (path, position) = match Target::parse(index.destination_at(byte)?)? {
+        Target::parse(index.destination_at(byte)?)
+    }
+
+    fn prepare_markdown_link(&self) -> anyhow::Result<PreparedLink> {
+        let document = self.current_buffer();
+        let (path, position) = match self.markdown_link_target()? {
             Target::Local { path, position } => (path, position),
             Target::External(url) => {
                 return Ok(PreparedLink {
diff --git a/src/editor/rendering.rs b/src/editor/rendering.rs
index 359ee19c8..65fdadb22 100644
--- a/src/editor/rendering.rs
+++ b/src/editor/rendering.rs
@@ -29,6 +29,7 @@ use crate::{
     color::{blend_color, ensure_minimum_contrast, Color},
     config::{CursorShape, FormattingProvider, KeyAction, PickerIconStyle, StatuslineSection},
     editor::RenderCommand,
+    local_paths::local_path,
     lsp::{Diagnostic, DiagnosticSeverity},
     notification::{NotificationCounts, NotificationState, Severity},
     plugin::{rpc::RpcStatuslineSide, DecorationAnchor},
@@ -41,7 +42,7 @@ use crate::{
         is_control_grapheme, is_printable_ascii, trim_line_ending, truncate_display_width,
         truncate_display_width_from_end, truncate_display_width_with_marker, TruncationSide,
     },
-    utils::{expand_user_path, get_workspace_path},
+    utils::{expand_user_path, get_workspace_path, git_stays_local},
     window::WindowId,
 };
 
@@ -744,12 +745,7 @@ fn git_head_path(search_dir: &Path) -> Option<PathBuf> {
         let Some(git_dir) = contents.trim().strip_prefix("gitdir:") else {
             continue;
         };
-        let git_dir = PathBuf::from(git_dir.trim());
-        let git_dir = if git_dir.is_absolute() {
-            git_dir
-        } else {
-            ancestor.join(git_dir)
-        };
+        let git_dir = local_path(Path::new(git_dir.trim()), ancestor)?;
         return Some(git_dir.join("HEAD"));
     }
     None
@@ -795,6 +791,7 @@ fn git_repository_root(search_dir: &Path) -> Option<PathBuf> {
     search_dir
         .ancestors()
         .find(|ancestor| ancestor.join(".git").exists())
+        .filter(|root| git_stays_local(root))
         .map(Path::to_path_buf)
 }
 
@@ -6776,6 +6773,16 @@ mod tests {
             Some("01234567")
         );
 
+        // The same place, written like a share.
+        #[cfg(unix)]
+        {
+            let elsewhere = tempfile::tempdir().unwrap();
+            let pointer = format!("gitdir: /{}\n", git_dir.path().display());
+            fs::write(elsewhere.path().join(".git"), pointer).unwrap();
+            assert_eq!(git_branch_from_head(elsewhere.path()), None);
+            assert_eq!(git_repository_root(elsewhere.path()), None);
+        }
+
         let linked_source = worktree.path().join("src/main.rs");
         fs::create_dir_all(linked_source.parent().unwrap()).unwrap();
         fs::write(&linked_source, "fn main() {}\n").unwrap();
diff --git a/src/editor/workspace_search.rs b/src/editor/workspace_search.rs
index d89d3b867..ddf67e8c5 100644
--- a/src/editor/workspace_search.rs
+++ b/src/editor/workspace_search.rs
@@ -15,12 +15,20 @@ use tokio::sync::Mutex;
 use super::{PluginRequest, RequestId, Runtime};
 use red_workspace_search::{Outcome, SearchMatch, WorkspaceSearch};
 
-#[derive(Default)]
 pub(super) struct Service {
     engine: Arc<Mutex<WorkspaceSearch>>,
     pending: HashMap<RequestId, Pending>,
 }
 
+impl Default for Service {
+    fn default() -> Self {
+        Self {
+            engine: Arc::new(Mutex::new(crate::local_walk::content_search())),
+            pending: HashMap::new(),
+        }
+    }
+}
+
 struct Pending {
     cancelled: Arc<AtomicBool>,
     task: tokio::task::JoinHandle<()>,
diff --git a/src/explore/index.rs b/src/explore/index.rs
index 2a5a859a4..07950d6a1 100644
--- a/src/explore/index.rs
+++ b/src/explore/index.rs
@@ -436,12 +436,12 @@ pub fn files_defining(
 
 fn workspace_files(root: &Path, registry: &LanguageRegistry, stop: &AtomicBool) -> Vec<PathBuf> {
     let mut files = Vec::new();
-    let walker = ignore::WalkBuilder::new(root)
+    let mut builder = ignore::WalkBuilder::new(root);
+    builder
         .standard_filters(true)
         .hidden(true)
-        .max_depth(Some(16))
-        .build();
-    for entry in walker.flatten() {
+        .max_depth(Some(16));
+    for entry in crate::local_walk::walk(builder, root, true, |_| true).flatten() {
         if stop.load(Ordering::Relaxed) {
             break;
         }
@@ -548,6 +548,9 @@ fn diff_summary(root: &Path, base: &str) -> String {
 }
 
 fn git(root: &Path, args: &[&str]) -> Option<String> {
+    if !crate::utils::git_stays_local(root) {
+        return None;
+    }
     let output = Command::new("git")
         .arg("-C")
         .arg(root)
diff --git a/src/inline_context.rs b/src/inline_context.rs
index 51706de1b..3e0b343c4 100644
--- a/src/inline_context.rs
+++ b/src/inline_context.rs
@@ -261,15 +261,12 @@ impl InlineContextSnapshot {
         let started = Instant::now();
         let mut files = BTreeSet::new();
         let mut truncated = false;
-        for (index, entry) in ignore::WalkBuilder::new(&self.root)
-            .follow_links(false)
-            .hidden(false)
-            .filter_entry(|entry| {
-                !crate::workspace_access::is_vcs_metadata_path(Path::new(entry.file_name()))
-            })
-            .build()
-            .enumerate()
-        {
+        let mut builder = ignore::WalkBuilder::new(&self.root);
+        builder.follow_links(false).hidden(false);
+        let entries = crate::local_walk::walk(builder, &self.root, true, |entry| {
+            !crate::workspace_access::is_vcs_metadata_path(Path::new(entry.file_name()))
+        });
+        for (index, entry) in entries.enumerate() {
             if index >= 65_536
                 || started.elapsed() >= Duration::from_secs(5)
                 || files.len() >= MAX_FILES
@@ -468,6 +465,10 @@ fn bounded_text(text: &str, limit: usize) -> &str {
 
 /// Only fixed read-only Git plumbing is used: no shell, diff driver, hook, or fetch.
 async fn git_output(root: &Path, args: &[&str], limit: usize) -> Result<Vec<u8>> {
+    ensure!(
+        crate::utils::git_stays_local(root),
+        "the Git repository is on another computer"
+    );
     timeout(Duration::from_secs(5), async {
         let mut child = Command::new("git")
             .arg("--no-optional-locks")
diff --git a/src/lib.rs b/src/lib.rs
index 1ec65a669..284c34523 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -61,6 +61,8 @@ pub mod keyboard;
 pub mod language;
 pub mod language_tools;
 mod learn;
+mod local_paths;
+mod local_walk;
 pub mod logger;
 pub mod lsp;
 pub mod markdown_fence;
diff --git a/src/local_paths.rs b/src/local_paths.rs
new file mode 100644
index 000000000..d48227343
--- /dev/null
+++ b/src/local_paths.rs
@@ -0,0 +1,179 @@
+//! Which paths Red reads by itself: those on this computer, and on the network share
+//! that the project is on. The user can open files anywhere.
+
+use std::{
+    borrow::Cow,
+    path::{Component, Path, PathBuf, Prefix},
+};
+
+/// `path`, as seen from `base`, if it is on this computer or on the share of `base`.
+pub(crate) fn local_path(path: &Path, base: &Path) -> Option<PathBuf> {
+    let (path, base) = (&*plain(path), &*plain(base));
+    let joined = base.join(path);
+    let on_own_share = |path: &Path| share(path).is_some_and(|own| Some(own) == share(base));
+    // `//server/share`, where Windows takes both slashes in any mix, and `\??\`,
+    // which can stand for the same. Such a path has to name the share itself.
+    let text = path.to_string_lossy();
+    let mut start = text.chars();
+    let mut slash = || matches!(start.next(), Some('/' | '\\'));
+    if slash() && slash() && !on_own_share(path) || text.starts_with(r"\??\") {
+        return None;
+    }
+    let local = match other_than_drive(&joined) {
+        None => true,
+        // Such as a disk without a letter, if `base` is there.
+        Some(prefix @ Prefix::Verbatim(_)) => Some(prefix) == other_than_drive(base),
+        Some(_) => on_own_share(&joined),
+    };
+    local.then_some(joined)
+}
+
+/// `\\?\C:\x` as `C:\x`, and `\\?\UNC\server\share` as `\\server\share`. Windows writes
+/// the real place of a file like the first, and takes other slashes there, too. Both
+/// ways to write a place count as the same.
+fn plain(path: &Path) -> Cow<'_, Path> {
+    let is_slash = |byte: &u8| matches!(byte, b'/' | b'\\');
+    let rest = path.to_str().and_then(|text| match text.as_bytes() {
+        [a, b, b'?', c, ..] if [a, b, c].into_iter().all(is_slash) => Some(&text[4..]),
+        _ => None,
+    });
+    match rest.map(str::as_bytes) {
+        Some([drive, b':', slash, ..]) if drive.is_ascii_alphabetic() && is_slash(slash) => {
+            Path::new(rest.unwrap_or_default()).into()
+        }
+        Some([b'u' | b'U', b'n' | b'N', b'c' | b'C', slash, ..]) if is_slash(slash) => {
+            PathBuf::from(format!(r"\\{}", &rest.unwrap_or_default()[4..])).into()
+        }
+        _ => path.into(),
+    }
+}
+
+/// The share or device that a Windows path starts with.
+fn other_than_drive(path: &Path) -> Option<Prefix<'_>> {
+    match path.components().next() {
+        Some(Component::Prefix(prefix)) => {
+            Some(prefix.kind()).filter(|kind| !matches!(kind, Prefix::Disk(_)))
+        }
+        _ => None,
+    }
+}
+
+/// Server and share of a [`plain`] Windows path.
+fn share(path: &Path) -> Option<(String, String)> {
+    match other_than_drive(path)? {
+        // `//?/x` has no server, only another way to write a path.
+        Prefix::UNC(server, _) if server == "?" => None,
+        Prefix::UNC(server, share) => Some((
+            server.to_string_lossy().to_lowercase(),
+            share.to_string_lossy().to_lowercase(),
+        )),
+        _ => None,
+    }
+}
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn drives_and_shares_can_be_written_in_two_ways() {
+        for drive in [r"\\?\C:\a", "//?/C:/a", r"\/?\c:/a"] {
+            assert_eq!(plain(Path::new(drive)), Path::new(&drive[4..]));
+        }
+        for share in [r"\\?\UNC\host.example\share", "//?/unc/host.example\\share"] {
+            let same = Path::new(r"\\host.example\share");
+            assert_eq!(plain(Path::new(share)), same, "{share}");
+            assert_eq!(local_path(Path::new(share), Path::new("work")), None);
+        }
+        for other in [
+            r"\\?\C:",
+            r"\\?\C:a",
+            r"\\?\UNCLE\a",
+            r"\\?\Volume{1}\a",
+            r"\\.\C:\a",
+            r"\??\C:\a",
+            "//C:/a",
+        ] {
+            assert_eq!(plain(Path::new(other)), Path::new(other));
+            assert_eq!(local_path(Path::new(other), Path::new("work")), None);
+        }
+    }
+
+    #[cfg(windows)]
+    #[test]
+    fn a_project_on_a_drive_reaches_only_drives() {
+        for base in [r"C:\work", r"\\?\C:\work", "//?/C:/work"] {
+            let reached = |path: &str| local_path(Path::new(path), Path::new(base));
+            for own in [
+                r"C:\work\a",
+                r"\\?\C:\work\a",
+                "//?/C:/work/a",
+                "a",
+                r"\work\a",
+            ] {
+                assert_eq!(
+                    reached(own).unwrap(),
+                    Path::new(r"C:\work\a"),
+                    "{own} from {base}"
+                );
+            }
+            assert_eq!(reached(r"\\?\D:\a").unwrap(), Path::new(r"D:\a"));
+            // `..` ends at the drive.
+            let up = reached("//?/C:/../UNC/host.example/share/a").unwrap();
+            assert_eq!(
+                std::path::absolute(up).unwrap(),
+                Path::new(r"C:\UNC\host.example\share\a")
+            );
+            for other in [
+                "//host.example",
+                "//host.example/share/a",
+                r"\\?\UNC\host.example\share\a",
+                "//?/UNC/host.example/share/a",
+                r"\\?\Volume{1}\a",
+                r"\\.\C:\a",
+                r"\\.\UNC\host.example\share\a",
+                r"\??\C:\a",
+            ] {
+                assert_eq!(reached(other), None, "{other} from {base}");
+            }
+        }
+    }
+
+    #[cfg(windows)]
+    #[test]
+    fn a_project_on_a_share_reaches_only_that_share() {
+        for base in [
+            r"\\host.example\share\work",
+            r"\\?\UNC\host.example\share\work",
+            "//?/UNC/host.example/share/work",
+        ] {
+            let reaches = |path: &str| local_path(Path::new(path), Path::new(base)).is_some();
+            for own in [
+                "a",
+                r"..\a",
+                "//HOST.example/Share/a",
+                r"\\host.example\share\a",
+                r"\\?\UNC\host.example\share\a",
+                "//?/UNC/host.example/share/a",
+                "C:/a",
+                r"\\?\C:\a",
+            ] {
+                assert!(reaches(own), "{own} from {base}");
+            }
+            for other in [
+                "//other.example/share/a",
+                r"\\host.example\other\a",
+                r"\\?\UNC\other.example\share\a",
+                r"\\.\pipe\a",
+                "//host.example",
+                "//other.example",
+                "//other.example//share/a",
+                r"\\other.example\",
+                "//?/UNC/other.example/share/a",
+                "//?/pipe/a",
+            ] {
+                assert!(!reaches(other), "{other} from {base}");
+            }
+        }
+    }
+}
diff --git a/src/local_walk.rs b/src/local_walk.rs
new file mode 100644
index 000000000..9aa0b1606
--- /dev/null
+++ b/src/local_walk.rs
@@ -0,0 +1,256 @@
+//! Walks through the files of a project, with the exclude lists of its local checkouts.
+
+use std::path::Path;
+
+use ignore::{DirEntry, Error, WalkBuilder};
+use red_workspace_search::{walk, Checkouts, WorkspaceSearch};
+
+use crate::utils::{git_stays_local, is_local_checkout};
+
+/// Everything below `root` that `keep` lets through. A checkout whose repository is not
+/// local is one entry, without its files.
+pub(crate) fn walk(
+    mut builder: WalkBuilder,
+    root: &Path,
+    excludes: bool,
+    keep: impl Fn(&DirEntry) -> bool + Send + Sync + 'static,
+) -> impl Iterator<Item = Result<DirEntry, Error>> {
+    let excludes = excludes && git_stays_local(root);
+    builder.git_exclude(excludes);
+    let enters = move |folder: &DirEntry| !excludes || is_local_checkout(folder.path());
+    walk::walk(builder, enters, keep)
+}
+
+/// What is directly in a folder.
+pub(crate) fn list(
+    mut builder: WalkBuilder,
+    folder: &Path,
+    excludes: bool,
+    keep: impl Fn(&DirEntry) -> bool + Send + Sync + 'static,
+) -> impl Iterator<Item = Result<DirEntry, Error>> {
+    builder.git_exclude(excludes && git_stays_local(folder));
+    walk::walk(builder, |_| false, keep)
+}
+
+/// Whether a walk that uses exclude lists goes on with this entry.
+pub(crate) fn enters(entry: &DirEntry) -> bool {
+    !walk::is_folder(entry) || is_local_checkout(entry.path())
+}
+
+/// The search for text in files.
+pub(crate) fn content_search() -> WorkspaceSearch {
+    WorkspaceSearch::new(Checkouts {
+        around: git_stays_local,
+        enters: is_local_checkout,
+    })
+}
+
+#[cfg(all(test, unix))]
+mod tests {
+    use std::{
+        collections::BTreeSet,
+        fs,
+        path::PathBuf,
+        process::Command,
+        sync::{atomic::AtomicBool, mpsc},
+        thread,
+        time::Duration,
+    };
+
+    use red_workspace_search::{Query, Visibility};
+
+    use super::*;
+
+    fn write(path: PathBuf, text: &str) {
+        fs::create_dir_all(path.parent().unwrap()).unwrap();
+        fs::write(path, text).unwrap();
+    }
+
+    fn names(root: &Path, entries: impl Iterator<Item = Result<DirEntry, Error>>) -> Vec<String> {
+        let entries = entries.map(|entry| entry.unwrap().into_path());
+        let names: BTreeSet<_> = entries
+            .filter_map(|path| Some(path.strip_prefix(root).ok()?.to_str()?.to_string()))
+            .filter(|name| !name.is_empty())
+            .collect();
+        names.into_iter().collect()
+    }
+
+    fn walked(root: &Path) -> Vec<String> {
+        let mut builder = WalkBuilder::new(root);
+        builder.hidden(false).git_global(false);
+        let not_git = |entry: &DirEntry| entry.file_name() != ".git";
+        names(root, walk(builder, root, true, not_git))
+    }
+
+    /// A project with an ordinary checkout, a worktree and a submodule in it. Each has a
+    /// file `kept`, and a file `excluded` that is on its list.
+    fn project() -> tempfile::TempDir {
+        let project = tempfile::tempdir().unwrap();
+        let root = project.path();
+        let git = |folder: &Path, args: &[&str]| {
+            let mut git = Command::new("git");
+            git.args(["-c", "user.name=a", "-c", "user.email=a@example.invalid"])
+                .args([
+                    "-c",
+                    "protocol.file.allow=always",
+                    "-c",
+                    "commit.gpgsign=false",
+                ])
+                .arg("-C")
+                .arg(folder)
+                .args(args);
+            assert!(git.output().unwrap().status.success(), "{args:?}");
+        };
+        for folder in ["source", "root", "root/checkout"] {
+            fs::create_dir(root.join(folder)).unwrap();
+            git(&root.join(folder), &["init", "-q"]);
+            git(
+                &root.join(folder),
+                &["commit", "-q", "--allow-empty", "-m", "a"],
+            );
+        }
+        let top = root.join("root");
+        git(&top, &["worktree", "add", "-q", "worktree"]);
+        git(&top, &["submodule", "add", "-q", "../source", "submodule"]);
+        for list in [".git", "checkout/.git", ".git/modules/submodule"] {
+            write(top.join(list).join("info/exclude"), "excluded\n");
+        }
+        for folder in ["", "checkout", "worktree", "submodule"] {
+            write(top.join(folder).join("kept"), "");
+            write(top.join(folder).join("excluded"), "");
+        }
+        project
+    }
+
+    #[test]
+    fn checkouts_in_a_project_show_as_in_any_walk() {
+        let project = project();
+        let root = project.path().join("root");
+        let mut builder = WalkBuilder::new(&root);
+        builder.hidden(false).git_global(false);
+        builder.filter_entry(|entry| entry.file_name() != ".git");
+        let usual = names(&root, builder.build());
+        assert_eq!(walked(&root), usual);
+        for name in ["kept", "checkout/kept", "worktree/kept", "submodule/kept"] {
+            assert!(usual.iter().any(|usual| usual == name), "{name}: {usual:?}");
+        }
+        for name in ["excluded", "checkout/excluded", "worktree/excluded"] {
+            assert!(
+                !usual.iter().any(|usual| usual == name),
+                "{name}: {usual:?}"
+            );
+        }
+        assert_eq!(walked(&root.join("worktree")), ["kept"]);
+    }
+
+    /// `//tmp/x` is the same place as `/tmp/x` here, written like a share. A list that
+    /// hides nothing was not read.
+    #[test]
+    fn a_checkout_with_another_repository_is_one_entry() {
+        for folder in ["one", "a/b/c/one"] {
+            let place = tempfile::tempdir().unwrap();
+            let (root, git) = (place.path().join("root"), place.path().join("git"));
+            let one = root.join(folder);
+            write(git.join("info/exclude"), "listed\n");
+            write(one.join("listed"), "");
+            write(one.join("kept"), "");
+            for (pointer, common, entered) in [("", "", true), ("/", "", false), ("", "/", false)] {
+                write(
+                    git.join("commondir"),
+                    &format!("{common}{}\n", git.display()),
+                );
+                let pointer = format!("gitdir: {pointer}{}\n", git.display());
+                write(one.join(".git"), &pointer);
+                let own = |name: &str| format!("{folder}/{name}");
+                let walked = walked(&root);
+                assert!(walked.contains(&folder.to_string()), "{walked:?}");
+                assert_eq!(walked.contains(&own("kept")), entered, "{walked:?}");
+                assert!(!walked.contains(&own("listed")), "{walked:?}");
+
+                // As the project itself, it shows its files.
+                let mut inside = vec!["kept", "listed"];
+                inside.truncate(if entered { 1 } else { 2 });
+                assert_eq!(self::walked(&one), inside);
+            }
+        }
+    }
+
+    /// A pipe without a writer holds up everyone who reads it.
+    #[test]
+    fn the_repository_of_a_folder_that_is_only_listed_is_not_read() {
+        let place = tempfile::tempdir().unwrap();
+        let (root, git) = (place.path().join("root"), place.path().join("git"));
+        let pipe = git.join("commondir");
+        write(root.join("one/kept"), "");
+        write(
+            root.join("two/.git"),
+            &format!("gitdir: /{}\n", git.display()),
+        );
+        fs::create_dir(&git).unwrap();
+        nix::unistd::mkfifo(&pipe, nix::sys::stat::Mode::S_IRWXU).unwrap();
+
+        let (sender, done) = mpsc::channel();
+        let folder = root.clone();
+        thread::spawn(move || {
+            let listed = names(
+                &folder,
+                list(WalkBuilder::new(&folder), &folder, true, |_| true),
+            );
+            sender.send((listed, walked(&folder))).unwrap();
+        });
+        let (listed, walked) = done
+            .recv_timeout(Duration::from_secs(60))
+            .expect("the walk read the other repository");
+        assert_eq!(listed, ["one", "two"]);
+        assert_eq!(walked, ["one", "one/kept", "two"]);
+    }
+
+    /// The first search reads the files. A later one also has an index of them.
+    #[test]
+    fn a_search_for_text_shows_the_same_checkouts() {
+        let place = tempfile::tempdir().unwrap();
+        let (root, git) = (place.path().join("root"), place.path().join("git"));
+        write(root.join("one/kept"), "text");
+        write(root.join("two/kept"), "text");
+        let pointer = format!("gitdir: /{}\n", git.display());
+        write(root.join("two/.git"), &pointer);
+        fs::create_dir(&git).unwrap();
+        nix::unistd::mkfifo(&git.join("commondir"), nix::sys::stat::Mode::S_IRWXU).unwrap();
+
+        let (sender, done) = mpsc::channel();
+        thread::spawn(move || {
+            for (folder, found) in [(root.clone(), "one/kept"), (root.join("two"), "kept")] {
+                let mut search = content_search();
+                let query = Query {
+                    pattern: "text".into(),
+                    regex: false,
+                    visibility: Visibility::default(),
+                };
+                loop {
+                    let result = search.search(&folder, &query, &AtomicBool::new(false));
+                    let result = result.unwrap();
+                    let paths: Vec<_> = result.matches.iter().map(|one| &one.path).collect();
+                    assert_eq!(paths, [Path::new(found)]);
+                    if result.index_ready {
+                        break;
+                    }
+                    thread::sleep(Duration::from_millis(5));
+                }
+            }
+            sender.send(()).unwrap();
+        });
+        done.recv_timeout(Duration::from_secs(60))
+            .expect("the search ends");
+    }
+
+    #[test]
+    fn a_folder_can_be_opened_through_a_link() {
+        let place = tempfile::tempdir().unwrap();
+        write(place.path().join("real/folder/file"), "");
+        let link = place.path().join("link");
+        std::os::unix::fs::symlink(place.path().join("real"), &link).unwrap();
+        assert_eq!(walked(&link), ["folder", "folder/file"]);
+        let listed = list(WalkBuilder::new(&link), &link, true, |_| true);
+        assert_eq!(names(&link, listed), ["folder"]);
+    }
+}
diff --git a/src/plugin/process.rs b/src/plugin/process.rs
index bebbd0d8b..412d59a43 100644
--- a/src/plugin/process.rs
+++ b/src/plugin/process.rs
@@ -13,7 +13,7 @@ use std::{
     collections::{HashMap, VecDeque},
     ffi::OsString,
     io::{BufRead, BufReader, Read, Write},
-    path::PathBuf,
+    path::{Path, PathBuf},
     process::{Command, Stdio},
     sync::mpsc::{self, Receiver, Sender, SyncSender},
     thread,
@@ -25,6 +25,8 @@ use uuid::Uuid;
 
 use crate::config::PluginPermissions;
 
+/// A Git directory that never is one.
+const NO_REPOSITORY: &str = if cfg!(windows) { "NUL" } else { "/dev/null" };
 const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(10);
 pub const MAX_PROCESSES_PER_PLUGIN: usize = 16;
 const MAX_PENDING_PROCESS_EVENTS: usize = 16;
@@ -213,6 +215,11 @@ impl ProcessManager {
             );
             command.env(key, value);
         }
+        let cwd = options.cwd.as_deref().unwrap_or(Path::new("."));
+        if is_git(&options.command) && !crate::utils::git_stays_local(cwd) {
+            // As in a folder without a repository, Git then says that there is none.
+            command.env("GIT_DIR", NO_REPOSITORY);
+        }
         if let Some(cwd) = options.cwd {
             command.current_dir(cwd);
         }
@@ -383,6 +390,12 @@ impl ProcessManager {
     }
 }
 
+fn is_git(command: &str) -> bool {
+    Path::new(command)
+        .file_stem()
+        .is_some_and(|name| name.eq_ignore_ascii_case("git"))
+}
+
 fn is_allowed_environment_key(key: &str) -> bool {
     matches!(
         key,
@@ -614,6 +627,35 @@ mod tests {
         )]))
     }
 
+    #[cfg(unix)]
+    #[test]
+    fn git_runs_with_a_local_repository() {
+        let folder = tempfile::tempdir().unwrap();
+        let folder = folder.path().canonicalize().unwrap();
+        let (repo, checkout) = (folder.join("repo"), folder.join("checkout"));
+        let made = Command::new("git").args(["init", "-q"]).arg(&repo).status();
+        assert!(made.unwrap().success());
+        std::fs::create_dir(&checkout).unwrap();
+        let git = repo.join(".git").display().to_string();
+        // `//tmp/x` is the same place here, written like a share.
+        for (pointer, code) in [(git.clone(), 0), (format!("/{git}"), 128)] {
+            std::fs::write(checkout.join(".git"), format!("gitdir: {pointer}\n")).unwrap();
+            let mut manager = manager_with_commands(&["git"]);
+            let options = ProcessSpawnOptions {
+                command: "git".to_string(),
+                args: vec!["rev-parse".to_string(), "--git-dir".to_string()],
+                cwd: Some(checkout.clone()),
+                ..ProcessSpawnOptions::default()
+            };
+            manager.spawn("test", options).unwrap();
+            let events = collect_until_exit(&mut manager);
+            let exited = events.iter().any(
+                |event| matches!(event, ProcessEvent::Exit { code: got, .. } if *got == Some(code)),
+            );
+            assert!(exited, "{pointer}: {events:?}");
+        }
+    }
+
     fn collect_until_exit(manager: &mut ProcessManager) -> Vec<ProcessEvent> {
         let deadline = Instant::now() + Duration::from_secs(5);
         let mut events = Vec::new();
diff --git a/src/ui/picker.rs b/src/ui/picker.rs
index 492f95b76..d6a0f9caa 100644
--- a/src/ui/picker.rs
+++ b/src/ui/picker.rs
@@ -29,7 +29,7 @@ use std::{
     cmp::Reverse,
     collections::{HashMap, VecDeque},
     io::{self, BufRead as _, BufReader, Read as _, Seek as _, SeekFrom},
-    path::PathBuf,
+    path::{Path, PathBuf},
     sync::Arc,
     time::{Instant, SystemTime},
 };
@@ -41,6 +41,7 @@ use crate::{
     config::{PickerIconStyle, PickerIconsConfig, PickerInputPosition},
     highlighter::{style_info_to_highlight_spans, HighlightSpan, Highlighter, LanguageRegistry},
     keyboard::is_word_backspace,
+    local_paths::local_path,
     plugin_contract::dialogs::{PickerCallback, PickerHandle},
     theme::{SelectionForegroundPriority, Style, Theme, Tone},
     ui::RenderBuffer,
@@ -48,6 +49,7 @@ use crate::{
         byte_to_char, char_slice, delete_last_word, display_width, fit_display_width,
         is_printable_ascii, truncate_display_width,
     },
+    utils::get_workspace_path,
 };
 
 use super::{
@@ -2780,7 +2782,7 @@ impl Picker {
         let override_contents = self.location_preview_overrides.get(path);
         let metadata = override_contents
             .is_none()
-            .then(|| std::fs::metadata(path).ok())
+            .then(|| std::fs::metadata(preview_file(path)?).ok())
             .flatten();
         let modified = metadata
             .as_ref()
@@ -3700,7 +3702,15 @@ fn read_location_window(
     Ok((text, None, source_offset))
 }
 
+/// Files on this computer and on the project's own share have a preview. Others show when
+/// the user opens them.
+fn preview_file(path: &str) -> Option<PathBuf> {
+    local_path(Path::new(path), &get_workspace_path())
+}
+
 fn open_location_preview(path: &str) -> io::Result<std::fs::File> {
+    let file = preview_file(path)
+        .ok_or_else(|| io::Error::other("it is on another computer. Open it to see it"))?;
     let mut options = std::fs::OpenOptions::new();
     options.read(true);
     #[cfg(unix)]
@@ -3709,7 +3719,7 @@ fn open_location_preview(path: &str) -> io::Result<std::fs::File> {
 
         options.custom_flags(nix::libc::O_NONBLOCK);
     }
-    let file = options.open(path)?;
+    let file = options.open(file)?;
     if !file.metadata()?.is_file() {
         return Err(io::Error::new(
             io::ErrorKind::InvalidData,
@@ -7204,6 +7214,27 @@ mod tests {
         assert!(preview.text.len() <= super::MAX_UNFOCUSED_PREVIEW_BYTES as usize);
     }
 
+    #[cfg(unix)]
+    #[test]
+    fn local_locations_have_a_preview() {
+        let file = tempfile::NamedTempFile::new().unwrap();
+        std::fs::write(file.path(), "contents\n").unwrap();
+        let path = file.path().to_str().unwrap();
+        let editor = test_editor();
+        let picker = Picker::new(/*title*/ None, &editor, &[], /*id*/ None);
+        assert_eq!(
+            &*picker.location_preview(path, None, 0, 8).text,
+            "contents\n"
+        );
+        // The same file here, written like a share.
+        let preview = picker.location_preview(&format!("/{path}"), None, 0, 8);
+        assert!(
+            preview.text.contains("on another computer"),
+            "{}",
+            preview.text
+        );
+    }
+
     #[test]
     fn preview_lines_only_materializes_the_requested_window() {
         let text = "zero\r\none\ntwé\nthree\nfour";
diff --git a/src/utils.rs b/src/utils.rs
index cf0f086f8..f4438a70d 100644
--- a/src/utils.rs
+++ b/src/utils.rs
@@ -12,6 +12,8 @@ use std::{
 
 use path_absolutize::Absolutize;
 
+use crate::local_paths::local_path;
+
 /// Returns the ASCII-lowercased extension for language and server selection.
 pub fn normalized_extension(file: &str) -> Option<String> {
     Path::new(file)
@@ -241,6 +243,60 @@ pub(crate) fn git_checkout_root(directory: &Path) -> Option<&Path> {
         .find(|ancestor| ancestor.join(".git").exists())
 }
 
+/// The Git directory of a checkout, if it is local.
+pub(crate) fn git_directory(checkout: &Path) -> Option<PathBuf> {
+    let marker = checkout.join(".git");
+    if marker.is_dir() {
+        return Some(marker);
+    }
+    let pointer = std::fs::read_to_string(&marker).ok()?;
+    let target = pointer.trim().strip_prefix("gitdir:")?.trim();
+    local_path(Path::new(target), checkout)
+}
+
+/// What the worktrees of a repository share, if it is local.
+pub(crate) fn git_common_directory(git_directory: &Path) -> Option<PathBuf> {
+    match std::fs::read_to_string(git_directory.join("commondir")) {
+        Ok(target) => local_path(Path::new(target.trim()), git_directory),
+        Err(error) if error.kind() == io::ErrorKind::NotFound => Some(git_directory.to_owned()),
+        Err(_) => None,
+    }
+}
+
+/// Whether Git may run in `directory`, and its exclude lists count: every repository that
+/// Git can find from there is local. Also true without one.
+///
+/// Git goes on to the next folder up when a `.git` is not a repository, so all of them
+/// count. A folder without a `.git` can be a repository itself. In a checkout, that is
+/// only a part of the project.
+pub(crate) fn git_stays_local(directory: &Path) -> bool {
+    let Ok(directory) = std::path::absolute(directory) else {
+        return false;
+    };
+    let mut in_checkout = false;
+    directory.ancestors().all(|folder| {
+        if folder.join(".git").exists() {
+            in_checkout = true;
+            return has_local_repository(folder);
+        }
+        // A `HEAD` can be a link that names a branch without commits.
+        let has = |part: &str| folder.join(part).symlink_metadata().is_ok();
+        let is_repository = has("HEAD") && (has("commondir") || has("objects"));
+        !is_repository || (in_checkout && git_common_directory(folder).is_some())
+    })
+}
+
+/// Whether `folder` is a checkout with a local repository, or none at all.
+pub(crate) fn is_local_checkout(folder: &Path) -> bool {
+    !folder.join(".git").exists() || has_local_repository(folder)
+}
+
+fn has_local_repository(checkout: &Path) -> bool {
+    git_directory(checkout)
+        .and_then(|directory| git_common_directory(&directory))
+        .is_some()
+}
+
 /// Prefer the whole checkout over a nested language project. A language
 /// server can fall back to the editor cwd, even for a file outside it.
 pub(crate) fn file_workspace_root(
@@ -343,6 +399,73 @@ fn is_executable(path: &Path) -> bool {
 mod tests {
     use super::*;
 
+    /// `//tmp/x` is the same place as `/tmp/x` here, written like a share.
+    #[cfg(unix)]
+    #[test]
+    fn a_git_file_names_a_local_repository() {
+        let folder = tempfile::tempdir().unwrap();
+        let folder = folder.path().canonicalize().unwrap();
+        let (checkout, git) = (folder.join("checkout"), folder.join("repo/worktrees/one"));
+        let source = checkout.join("src");
+        std::fs::create_dir_all(&source).unwrap();
+        std::fs::create_dir_all(&git).unwrap();
+        assert!(git_stays_local(&source), "no repository");
+
+        let point_to = |target: &str| {
+            std::fs::write(checkout.join(".git"), format!("gitdir: {target}\n")).unwrap();
+        };
+        for own in ["../repo/worktrees/one", git.to_str().unwrap()] {
+            point_to(own);
+            assert!(git_directory(&checkout).unwrap().is_dir(), "{own}");
+            assert!(git_stays_local(&source), "{own}");
+        }
+        std::fs::write(git.join("commondir"), "../..\n").unwrap();
+        assert!(git_stays_local(&source));
+
+        std::fs::write(git.join("commondir"), format!("/{}\n", folder.display())).unwrap();
+        assert_eq!(git_common_directory(&git), None);
+        assert!(!git_stays_local(&source));
+
+        std::fs::remove_file(git.join("commondir")).unwrap();
+        point_to(&format!("/{}", git.display()));
+        assert_eq!(git_directory(&checkout), None);
+        assert!(!git_stays_local(&source));
+
+        // Git goes on to the checkout around a `.git` that is no repository.
+        std::fs::create_dir(source.join(".git")).unwrap();
+        assert!(!git_stays_local(&source));
+        point_to(git.to_str().unwrap());
+        assert!(git_stays_local(&source));
+    }
+
+    #[test]
+    fn a_folder_of_a_project_is_no_repository() {
+        let project = tempfile::tempdir().unwrap();
+        let folder = project.path().join("folder");
+        std::fs::create_dir(&folder).unwrap();
+        std::fs::create_dir(project.path().join(".git")).unwrap();
+        std::fs::write(folder.join("HEAD"), "ref: refs/heads/main\n").unwrap();
+        assert!(git_stays_local(&folder), "one file");
+        for part in ["objects", "commondir"] {
+            std::fs::write(folder.join(part), "../.git\n").unwrap();
+            assert!(!git_stays_local(&folder), "{part}");
+            assert!(git_stays_local(project.path()));
+            std::fs::remove_file(folder.join(part)).unwrap();
+        }
+        std::fs::write(folder.join("commondir"), b"\xff\n").unwrap();
+        assert_eq!(git_common_directory(&folder), None);
+        std::fs::remove_file(folder.join("commondir")).unwrap();
+
+        // Worktrees can be in the folder of the repository that they belong to.
+        std::fs::create_dir(folder.join("objects")).unwrap();
+        let worktree = folder.join("one");
+        std::fs::create_dir_all(folder.join("worktrees/one")).unwrap();
+        std::fs::create_dir(&worktree).unwrap();
+        std::fs::write(worktree.join(".git"), "gitdir: ../worktrees/one\n").unwrap();
+        std::fs::write(folder.join("worktrees/one/commondir"), "../..\n").unwrap();
+        assert!(git_stays_local(&worktree));
+    }
+
     #[test]
     fn file_workspace_prefers_the_nearest_checkout_including_worktrees() {
         let repo = tempfile::tempdir().unwrap();
diff --git a/src/workspace_access.rs b/src/workspace_access.rs
index dd789edd6..09d8e7ea7 100644
--- a/src/workspace_access.rs
+++ b/src/workspace_access.rs
@@ -117,6 +117,24 @@ pub(crate) fn resolve_agent_tool_path_kind(
     path: &str,
     is_dir: bool,
     allow_sensitive_paths: bool,
+) -> anyhow::Result<PathBuf> {
+    resolve_agent_path(root, path, |_| is_dir, allow_sensitive_paths)
+}
+
+/// For a path in the workspace that can be a file or a directory.
+pub(crate) fn resolve_agent_file_or_directory(
+    root: &Path,
+    path: &str,
+    allow_sensitive_paths: bool,
+) -> anyhow::Result<PathBuf> {
+    resolve_agent_path(root, path, Path::is_dir, allow_sensitive_paths)
+}
+
+fn resolve_agent_path(
+    root: &Path,
+    path: &str,
+    is_dir: impl FnOnce(&Path) -> bool,
+    allow_sensitive_paths: bool,
 ) -> anyhow::Result<PathBuf> {
     anyhow::ensure!(!path.is_empty(), "editor tool path cannot be empty");
     let path = Path::new(path);
@@ -167,7 +185,7 @@ pub(crate) fn resolve_agent_tool_path_kind(
         "editor tool path is a sensitive file; set [agent] allow_sensitive_paths = true to opt in"
     );
     anyhow::ensure!(
-        !agent_context_path_is_ignored(&normalized, root, is_dir),
+        !agent_context_path_is_ignored(&normalized, root, is_dir(&normalized)),
         "editor tool path is ignored by the workspace"
     );
     Ok(normalized)
@@ -336,3 +354,27 @@ fn read_file_at(directory: &File, relative: &str, limit: usize) -> Result<Option
     };
     Ok(String::from_utf8(bytes).ok())
 }
+
+#[cfg(test)]
+mod tests {
+    use super::*;
+
+    #[test]
+    fn a_file_or_directory_has_to_be_in_the_workspace() {
+        let root = tempfile::tempdir().unwrap();
+        let root = root.path().canonicalize().unwrap();
+        let looked = |_: &Path| -> bool { panic!("only for a path in the workspace") };
+        for path in ["//host.example/share/plugin", "../plugin", "/plugin"] {
+            assert!(
+                resolve_agent_path(&root, path, looked, false).is_err(),
+                "{path}"
+            );
+        }
+
+        fs::create_dir(root.join("plugin")).unwrap();
+        let inside = resolve_agent_file_or_directory(&root, "plugin", false).unwrap();
+        assert_eq!(inside, root.join("plugin"));
+        fs::write(root.join(".gitignore"), "plugin/\n").unwrap();
+        assert!(resolve_agent_file_or_directory(&root, "plugin", false).is_err());
+    }
+}
diff --git a/src/workspace_paths.rs b/src/workspace_paths.rs
index 7e2d78d7c..b59c9f438 100644
--- a/src/workspace_paths.rs
+++ b/src/workspace_paths.rs
@@ -22,6 +22,8 @@ use ignore::{DirEntry, WalkBuilder, WalkState};
 use once_cell::sync::OnceCell;
 use serde::Serialize;
 
+use crate::{local_walk, utils::git_stays_local};
+
 const MAX_INDEXED_PATHS: usize = 100_000;
 const MAX_TREE_SEARCH_MATCHES: usize = 48;
 const FILENAME_MATCH_BONUS: i64 = 120;
@@ -157,7 +159,7 @@ pub(crate) fn discover_workspace_paths(
 
     let mut entries = Vec::new();
     let mut truncated = false;
-    for result in builder.build() {
+    for result in local_walk::walk(builder, root, !options.ignored, not_vcs_metadata) {
         let entry = match result {
             Err(error) if skip_walk_error(&error, root) => continue,
             result => result.with_context(|| format!("failed to walk {}", root.display()))?,
@@ -213,9 +215,7 @@ fn workspace_walker(root: &Path, options: WorkspacePathOptions) -> WalkBuilder {
         .ignore(honor_ignores)
         .git_ignore(honor_ignores)
         .git_global(honor_ignores)
-        .git_exclude(honor_ignores)
-        .follow_links(false)
-        .filter_entry(not_vcs_metadata);
+        .follow_links(false);
     builder
 }
 
@@ -241,11 +241,17 @@ pub(crate) fn stream_workspace_files(
             max_entries: None,
         },
     );
-    builder.threads(
-        std::thread::available_parallelism()
-            .map_or(2, usize::from)
-            .min(8),
-    );
+    let excludes = !ignored && git_stays_local(root);
+    builder
+        .git_exclude(excludes)
+        .filter_entry(move |entry| {
+            not_vcs_metadata(entry) && (!excludes || local_walk::enters(entry))
+        })
+        .threads(
+            std::thread::available_parallelism()
+                .map_or(2, usize::from)
+                .min(8),
+        );
     let walker = builder.build_parallel();
     let (sender, receiver) = mpsc::sync_channel(8);
     std::thread::scope(|scope| {
```
