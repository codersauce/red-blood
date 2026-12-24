model: astra
effort: high
kind: tests
write: red/plugin/panel/testing_transcript.blood
write: red/plugin/panel/text_panel/layout_tests.blood
write: red/plugin/panel/text_panel/copy_tests.blood
write: red/plugin/panel/text_panel/scrollback_tests.blood
write: red/plugin/panel/text_panel/blocks_tests.blood
write: red/plugin/panel/text_panel/links_tests.blood
write: red/plugin/panel/render/transcript_tests.blood
write: red/plugin/panel/render/status_tests.blood
write: red/plugin/panel/render/surface_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests of the transcript in text panels

Plugins of red show conversations in side panels. Their transcript is declared in `red/plugin/panel/text_panel/` and `red/plugin/panel/render/`. Write the tests that the bodies have to pass, from the `tests` module at the end of `rust/red/src/plugin/panel.rs` (from line 8247).

**Translate** these tests, wherever they are in that module:

- `text_panel_blocks_deserialize_semantic_role_and_format`, `syntax_highlighted_text_panel_spans_preserve_panel_background`, `scrollback_highlight_skips_display_chrome`, `queued_cards_are_dimmed_in_every_format`, `turn_actions_on_a_queued_card_belong_to_the_sent_prompt_above_it`, `text_panel_code_blocks_preserve_source_and_refresh_highlights`, `text_panel_code_blocks_fall_back_and_reject_invalid_metadata`, `text_panel_links_support_keyboard_navigation_and_clicks` and `empty_text_panel_update_resets_scroll_and_restores_tail_following`.
- All from `text_panel_footer_keeps_shortcuts_visible_with_live_status` (11713) to `text_panel_render_reflows_to_actual_width_and_keeps_latest_line_visible` (12496).
- All from `text_panel_reuses_layout_until_content_or_stream_state_changes` (13180) to the end of the module.

**Rules**

- Improvements 24 and 28 are in the signatures: a panel has one view (`panel.current`), the picker suspends the whole view, one `TextPanelGeometry` says what each row shows, and each block keeps its own layout. Rust tests often read private fields. Read the same fact from its new place, such as `panel.current.viewport.offset()` for `scroll`. `red/plugin/panel/` has the declarations, and each stub names its Rust line. If a test only makes sense for the old structure, leave it out and say so.
- Expected values come from the Rust tests, never worked out by hand. Each test keeps its name as a sentence, its inputs and all its assertions. Don't weaken one.
- Tests that count work, such as reused layouts, stay.
- The clock comes from a service. Pass a fixed or stepped one, so that no test waits.
- Other jobs write tests of the same package at the same time. All files share the namespace `red.plugin`, so start the names of your private helpers with `transcript_test_`. Shared helpers of this job go into the `testing_...` file named above.
- Test files read well and stay under 500 lines. If a signature makes a test impossible, don't change it, and say so in your reply.
- The bodies still call `todo.port`. The tests compile now and fail when they run.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
