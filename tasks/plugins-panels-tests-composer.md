model: astra
effort: high
kind: tests
write: red/plugin/panel/testing_composer.blood
write: red/plugin/panel/text_panel/composer_tests.blood
write: red/plugin/panel/text_panel/draft_tests.blood
write: red/plugin/panel/text_panel/picker_tests.blood
write: red/plugin/panel/text_panel/history_tests.blood
write: red/plugin/panel/composer_keys_tests.blood
write: red/plugin/panel/keymap_tests.blood
write: red/plugin/panel/focus_tests.blood
write: red/plugin/panel/render/composer_tests.blood
write: red/plugin/panel/render/header_tests.blood
write: red/plugin/panel/render/picker_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests of the composer, picker and header of text panels

Plugins of red show conversations in side panels, with a prompt to write in, a picker for sessions and buttons in the title. They're declared in `red/plugin/panel/`, `text_panel/` and `render/`. Write the tests that the bodies have to pass, from the `tests` module at the end of `rust/red/src/plugin/panel.rs` (from line 8247).

**Translate** these tests, wherever they are in that module:

- `inline_handoff_draft_requires_confirmation_and_is_undoable`, and from `text_panel_composer_reuses_modal_operators_objects_and_visual_undo` (8899) to `temporary_picker_preview_reflows_without_affecting_session_hit_testing` (9501), except `file_tree_stays_outside_a_conversation_pane_on_the_same_side`.
- `text_panel_composer_edits_unicode_submits_and_recalls_history`.
- All from `escape_from_a_compact_transcript_returns_to_the_editor` (10196) to `legacy_text_panel_actions_keep_clickable_defaults` (11245), except the two about code blocks (`text_panel_code_blocks_...`).
- All from `composer_height_grows_with_wrapping_and_shrinks_with_the_draft` (11384) to `hidden_text_panel_preserves_draft_and_releases_layout` (11617).

Another session writes the bodies of `red.ui.PromptBuffer` and `red.editing.TextArea`, so the tests of the composer depend on them too.

**Rules**

- Improvements 24 and 28 are in the signatures: a panel has one view (`panel.current`), the picker suspends the whole view, one `TextPanelGeometry` says what each row shows, and each block keeps its own layout. Rust tests often read private fields. Read the same fact from its new place, such as `panel.current.viewport.offset()` for `scroll`. `red/plugin/panel/` has the declarations, and each stub names its Rust line. If a test only makes sense for the old structure, leave it out and say so.
- Expected values come from the Rust tests, never worked out by hand. Each test keeps its name as a sentence, its inputs and all its assertions. Don't weaken one.
- Tests that count work, such as reused layouts, stay.
- The clock comes from a service. Pass a fixed or stepped one, so that no test waits.
- Other jobs write tests of the same package at the same time. All files share the namespace `red.plugin`, so start the names of your private helpers with `composer_test_`. Shared helpers of this job go into the `testing_...` file named above.
- Test files read well and stay under 500 lines. If a signature makes a test impossible, don't change it, and say so in your reply.
- The bodies still call `todo.port`. The tests compile now and fail when they run.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
