# Markdown parser handoff

This package declares the parts of pulldown-cmark 0.13.6 used by red. The
production functions stop at `todo.port`. The recording readers and scanner
tests are executable. Rust paths below are relative to
`third_party/pulldown-cmark/`. Line ranges include intervening branches for
disabled extensions. Leave those branches out.

## Caller contract

`Parser.new(source, options)` borrows the Markdown and runs the block pass.
Options default to CommonMark. Set tables, strikethrough, tasks, alerts and
math independently. GFM here means alerts only. Keep red's different sets of
options distinct.

Read `reference_definitions()` before advancing. Then use `next()` or pass the
same resolver to each `next_with_broken_link_callback` call. One pull can
resolve the remaining inline chain before returning its first event. The
resolver borrows the label for the duration of the call and returns an
optional owned destination and title. See `pull_recorded_event` for a
resolver that updates caller state.

A pull iterator needs no event vector, works with Mermaid's nested loop and
early exit, and preserves the timing of callbacks. A stored closure is not
supported in Blood. A visitor would require explicit stop and resume state.
Both pulls use the same offset iterator. An end event repeats the whole
container's span. Tight paragraphs emit neither start nor end.

Keep the source alive and unchanged for as long as any returned
`Text.Source` is in use. `text.as_str(source)` lends either that slice or the
owned replacement. The payload range can differ from the event range, as
with backticks. Source ranges remain meaningful across pulls. A retained
event owns its replacements, so it never borrows a movable arena slot.
Moving side-table payloads out avoids copying them on emission.

## File ownership

File names in the tables omit `.blood`. Keep `package.blood`, `events.blood`
(public vocabulary from lib.rs 108–667 and parse.rs 192–196, 1883–1888),
`recordings_tests.blood` and the fixtures shared and unchanged. Each job
owns its listed files and may split its own helpers further. Keep free
functions private in namespace `cmark` so sibling files can call them
without publishing internals.

### Blocks

| Files | Rust lines | Responsibility |
|---|---|---|
| `tree`, `items`, `allocations` | tree.rs 15–177, 286–298 and parse.rs 50–188, 1562–1601, 2012–2160 | Arena, spine, payload indices, definition lookup |
| `containers` | parse.rs 1479–1560 | Prefix scanning for both passes |
| `blocks`, `lists` | firstpass.rs 27–447, 1511–1595, 2225–2239 | Container opening and closing, dispatch, lazy continuation, list tightness |
| `paragraphs`, `tables` | firstpass.rs 448–778, 1596–1699, 1973–2069, 2101–2179 | Interruptions, headings, table promotion, rows |
| `line`, `line_markers` | firstpass.rs 779–1222, 2266–2466 | Scalar delimiter loop, markers, breaks, flanking |
| `literal_blocks` | firstpass.rs 1228–1420, 1461–1510, 2181–2224 | HTML, fenced and indented code |
| `definitions` | firstpass.rs 380, 1750–1972 | Label, continuation, destination, title, first-wins insertion |
| `blocks_tests` | tools/recorder/cmark/record.rs, `list` and `show_body` | Compare every reachable node and definition before inline edits |

Use one-based node indices with a dummy root at zero. Zero also means no
node. Payload indices are zero-based. Keep `ItemBody` small and copyable.
Adjacent delimiter nodes must stay consecutive for emphasis arithmetic.
Start with `max(128, source.len() / 32)` nodes. Return the tree before
reset. Both the test and the inline constructor reset it. Read `cur` and
walk `spine` directly. Do not traverse detached arena entries.

In `parse_block`, reconcile the spine, open lists and quotes, handle a blank
line, then try indented code, HTML, rule, ATX, fence, definitions and
paragraph in that order. Pass the list start including outer indentation
to `open_list_item`. An alert can rebase `BlockStart` and proceed straight
to a leaf. Updating list flags requires writing back the changed enum.
Even `scan_containers(..., false)` can clear flags on the unvisited spine.
Preserve the repeated-blank-line shortcut at parse.rs 1494–1511.

In `parse_line`, keep one `LineState` across the scalar loop. Dispatch by
special byte. At EOL check active tables, odd backslashes, a possible table
separator, trailing spaces and soft break in order. Flush pending text when
no break item was produced. The optional end bound was only for heading
attributes. Scan the table header again after detaching provisional children.
Cap synthesized cells across a table at 2^18, including Rust's early return.
Math contexts reset per block, switch to counting beyond depth 25 and wrap
at eight bits. See firstpass.rs 483–546 and 958–1042.

Store winning definitions in source order. Use `fold_label` for insertion
and lookup, preserving the original normalized name. The ordered index
avoids attacker-chosen hash collisions and the random service required by
`SecureMap`. It costs logarithmic lookup. Skip folding on lookup when there
are no definitions. Definitions remain available after link emission.

### Scanners

| Files | Rust lines | Standalone test coverage to keep or extend |
|---|---|---|
| `text` | strings.rs 154–159 | Borrow unchanged ranges and owned replacements, including long UTF-8 strings |
| `scan_start`, `scan_bytes` | scanners.rs 99–513 | Partial tabs, rollback, list indentation, task whitespace, alerts, CR/LF/CRLF/EOF, byte classes |
| `scan_blocks` | scanners.rs 514–751, 799–845 | Fence closing rules, thematic-break failure offset, heading limits, empty columns, alignments, list overflow |
| `scan_entities`, `scan_tables` | scanners.rs 846–934, 1159–1206, entities.rs 25–end, puncttable.rs 25–end | Every generated entry, scalar boundaries, multi-scalar entities, numeric limits, invalid scalars, CR removal, escaped table pipes |
| `scan_links`, `scan_labels`, `fold` | scanners.rs 952–1007, 1340–1439, linklabel.rs 34–154, parse.rs 47 | Raw destinations, nesting, scheme and domain limits, escaped brackets and pipes, whitespace, blank lines, label length and case folding |
| `scan_html` | scanners.rs 34–98, 1009–1158, 1208–1339, 1440–1522 and parse.rs 2175–2180 | Block types 6/7, attributes, newline rejection or prefix removal, failed and repeated terminator searches |
| `scan_lines_tests`, `scan_words_tests`, `scan_links_tests` | scanners.rs 1524–end, linklabel.rs 156–end, puncttable.rs 1516–end | Independent of both parser passes. `fixtures/scanners.jsonl` and `tables.json` have Rust's answers. |

The scanner job writes `make-tables`, following `pkg/unicode/make-text-tables`.
Read the vendored entity and punctuation arrays and generate data files of
under 500 lines. Preserve all 2,125 names, Unicode expansions, mask offsets
and the upper cutoff. Match UniCase 2.9.0 for labels, including multi-scalar
folds. Its folding is in `third_party/unicase/map.rs`.
Single-character lowercase is insufficient.

`LineStart.default()` starts at zero. Pass the same byte suffix on every
operation, and save the entire cursor for rollback. Keep `min_hrule_offset`
to bound repeated thematic-break scans. For text scanners, pass the source
or a prefix starting at byte zero and the absolute start. `scan_link_dest`
and `scan_link_label_rest` return relative lengths. Autolinks return an
absolute end. Every returned source range is absolute. A newline handler
receives the suffix after EOL and returns the skip count or None to reject.

Preserve two surprising boundaries. At scanners.rs 982–987, testing
`nest > 32` before incrementing permits 33 levels. At linklabel.rs 59–124,
the 1,000 limit counts escapes and whitespace specially, counts every
ordinary high-bit byte and skips ordinary ASCII. Keep all four
`HtmlScanGuard` offsets across inline chains and use the original source
coordinates for them.

### Inlines and events

| Files | Rust lines | Responsibility |
|---|---|---|
| `cmark`, `iterator` | lib.rs 650–end of options and parse.rs 199–308, 1473–1477, 2183–2464 | Public pulls, reset, borrowed definitions and event conversion |
| `inline` | parse.rs 389–470, 866–876, 1448–1470 | Pass ordering, HTML and autolinks |
| `spans`, `delimiters` | parse.rs 471–602, 1291–1447, 1907–2010 | Code and math searches, cached closers, normalization |
| `links`, `inline_links`, `link_stack` | lib.rs 509–517 and parse.rs 331–380, 603–865, 1159–1290, 1751–1880 | Reference resolution, bracket matching, titles and tree rewrites |
| `emphasis` | parse.rs 992–1158, 1604–1749 | Delimiter matching, inside-out wrapping and final backslash breaks |
| `cmark_tests` | tools/recorder/cmark/record.rs, `answer` and `show` | Compare ordered events, callback requests and public definitions |

Build `InlineState` separately from the borrowed source. Forward the
resolver through the free functions. The first possible inline triggers
`handle_inline_pass1`, then `handle_emphasis_and_hard_break`. Keep
`current` and `previous` together. In pass 1 each handler leaves the cursor
at the next iteration, including Rust's early continues. Try autolinks
before inline HTML. Resolve code and math before processing their contents.
On a closing bracket try inline, then explicit, collapsed or shortcut
reference. Mark an explicit closer as tried even if lookup fails. Inline
and reference links splice children differently. Bound scans by the enclosing
block end, but use the complete source to read forward definitions.

* Start `link_ref_expansion_limit` at `max(source.len(), 100_000)`. At zero,
  skip lookup and callback. After success saturating-subtract destination
  plus title byte lengths, including a callback result. Only callback success
  changes the kind to Unknown.
* Preserve all nine emphasis lower bounds, the asymmetric setters, modulo
  three and both-flanking tests, truncation and tilde updates. Keep
  `LinkStack.disabled_ix` so disabling links visits only new openers.
* Reuse delimiter queues with a head index. Skip the first code opener,
  keep the math tombstone and preserve the distinction between an exhausted
  queue and an unpopulated map. Clear caches at the points Rust does.
  Repeated front removal or a fresh suffix search per opener can be quadratic.

## Verification

Run each job's test file from the workspace root with
`tools/limited --gb 4 --seconds 60 -- blood test pkg/cmark/FILE.blood --show-output`.
The scanner tests stand alone. Blocks need the scanner bodies. Offset events
need both. Each recording suite checks all 5,308 cases and prints the first
mismatched row in each of the first five differing texts. End tags carry
details omitted by the recorder, so there is a separate test for them.

After integration compare the 55 KB suite and the repeated delimiters in
`tools/recorder/cmark/speed.rs`. Check scaling as well as elapsed time,
especially for unmatched brackets, mixed emphasis, nested lists, HTML and
tables. Bound generated inputs inside the test program and use the same
external limits. This declaration stage has no parser timings.
