model: ada
effort: high
kind: translate
write: red/providers/flare/
write: red/providers/package.blood
check: export BLOOD_PKG_CACHE=$PWD/third_party/blood-packages && blood test red/providers/flare && blood check red/providers

# The program behind Flare: Claude Code or Codex

red is a text editor. This project translates it from Rust to Blood. Flare is a small layer in which the user tells the editor in their own words what to do. A model answers in plain text. Write the part that starts the user's agent program for that and talks with it: `rust/red/src/guide/voice.rs`, about 640 lines without its tests.

**Sources.** Work only from this folder, `~/code/red` and `~/code/vimlet` if you can reach them, Blood's own documentation, and public docs. Don't open anything else in `~/code`, above all not `red-k1`, `blood-is-red`, the `red.*` worktrees or red's branch `red-k1-pilot-reference`.

Read `PORTING.md` first. Rust red decides what's right: keep the names and the order of its steps, but follow the design below, where the Rust uses tasks and channels.

## What's there

- `red/providers/flare/words.blood`: `GuideSay` and `GuideHeard`, the words between the editor and this part
- `red/providers/flare/choice.blood`: which model (`Choice::model` and `Choice::about_model`)
- `red/providers/claude/process/{pipe,launch}.blood`: `ClaudePipe`, which starts and feeds Claude Code without waiting. Use it, if it fits.
- `red/providers/codex/process/{launch,state,setup,ending}.blood` and `red/providers/codex/threads.blood`: the agent's own Codex. It asks other things at its start, so it isn't the same, but `thread_config`, `required_hooks`, the JSON helpers and the message rules are.
- `red.system.json_rpc.MessagePrograms`, `red.system.utils.find_executable`, `red/system/private_storage.blood`
- `red/providers/script_tests.blood`: a stand-in for programs in tests

## The design

One struct per session, `GuideVoice`, that the editor's loop drives. Nothing waits (improvement 3 in `IMPROVEMENTS.md`):

```
pub fn GuideVoice.start(config: red.config.AgentConfig, version: str, briefing: str, now: u64) -> GuideVoice needs { … }
/// Takes what the editor says and what the program wrote. Returns whether anything happened.
pub fn GuideVoice.advance(mut voice: GuideVoice, mut says: std.VecDeque<GuideSay>, mut heard: std.VecDeque<GuideHeard>, now: u64) -> bool needs { … }
/// When `advance` has something to do even if nobody says anything.
pub fn GuideVoice.deadline(voice: GuideVoice) -> Option<u64>
/// Ends the program and takes its folder away.
pub fn GuideVoice.release(…) needs { … }
```

`now` is in nanoseconds and never goes back. `start` can't fail: what goes wrong is a `GuideHeard.Lost` from the next `advance`, with the words of the Rust. After `Lost`, the program is ended and its folder is gone, and `advance` does nothing more. Make the struct `linear`, or explain in your answer why it shouldn't be.

What must not get lost:

- The program runs in a new private folder (`red-flare-` and random letters, mode 0700), never in the project. It's gone when the session ends, in every case, also when the start fails.
- Claude reads the briefing from a file in that folder, because others can see a command line. Codex gets it in `thread/start`.
- No tools, no extensions, nothing saved. The arguments and messages have to be exactly those of the Rust.
- One question at a time. A newer one waits and replaces one that waits already.
- A stopped turn: Claude's `cancelled` list, and Codex's turn that has no name yet.
- 40 seconds of silence during an answer, 10 seconds for Claude to stop, 30 seconds for each answer of Codex's setup and for the whole setup. Every message of the program and every word of the editor starts the first two again, as Rust's `select!` in a loop does.
- A pipe without room keeps its message for later. A program that says a lot doesn't keep the editor's loop: take at most 64 events in one call.
- A line that isn't JSON is skipped while red answers questions. During Codex's setup it's an error, see the recording.

## The check

`red/providers/fixtures/guide_voices.jsonl` comes from Rust red with a stand-in program (`tools/recorder/red_parts/guide_voice.rs`, which also explains the words of the steps). Each row is a session: the settings, and for each step what happened, what red `said` to the program and what the editor `heard`. The first step has the arguments, the environment, and the files in the folder with their modes. Write `red/providers/flare/recordings_tests.blood`, which plays every row with a stand-in `MessagePrograms` layer and compares every step. `{name 1}` is the first UUID that red made up, `{folder}` the private folder, `{stand-in}/program` the program's path. The folder's name in `started` is random after `red-flare-`. Count the rows in the test (142), so that none can get lost.

Also write tests for what the recording can't show: the three time limits, a full pipe, a folder that can't be made, and one session with the real program service and a small script (see `red/providers/claude/process/live_tests.blood`), whose program and folder are gone afterwards.

If a recording and the Rust source seem to disagree, or a row can't pass, say so in your answer. Don't change the recording, and don't leave a row out.

Code style: one topic per file, each starts with a comment that names its Rust file, functions of at most about 40 lines, no lint findings. Comments say why. In your answer, name everything that behaves differently from the Rust, and anything that looks like a bug in it.
