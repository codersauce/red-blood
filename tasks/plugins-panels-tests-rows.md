model: astra
effort: high
kind: tests
write: red/plugin/panel/testing_rows.blood
write: red/plugin/panel/docking_tests.blood
write: red/plugin/panel/sizes_tests.blood
write: red/plugin/panel/restore_tests.blood
write: red/plugin/panel/placement_tests.blood
write: red/plugin/panel/row_panel_tests.blood
write: red/plugin/panel/row_search_tests.blood
write: red/plugin/panel/row_mouse_tests.blood
write: red/plugin/panel/render/panel_tests.blood
write: red/plugin/panel/render/rows_tests.blood
check: blood check && blood lint red/plugin

# Translate the tests of docking, sizes and row panels

Plugins of red show side panels: lists and trees of rows, and conversations. Their manager is declared in `red/plugin/panel/`. Write the tests that the bodies have to pass, from the `tests` module at the end of `rust/red/src/plugin/panel.rs` (from line 8247).

**Translate** these tests, wherever they are in that module:

- Docking, reservations, sizes, zoom, snapshots and dividers: all from `pane_zoom_reflows_scrollback_without_losing_its_source_cursor` (8366) to `active_text_panel_divider_does_not_highlight_another_pane` (8859), then `file_tree_stays_outside_a_conversation_pane_on_the_same_side`, `panel_remembers_independent_vertical_and_horizontal_sizes`, `restored_panel_layout_keeps_creation_defaults_and_both_axis_sizes`, `four_sided_panel_geometry_is_safe_in_tiny_terminals`, `panel_separators_clear_stale_editor_cells_after_reflow`, `multiple_right_panels_keep_their_reserved_separator_columns`, `conversation_panes_size_responsively_and_go_compact_when_cramped`, `conversation_panes_never_dock_below_the_readable_minimum`, `several_conversation_panes_share_the_room_beside_the_editor` and `right_text_panel_places_separator_to_its_left`.
- Row and tree panels: all from `focused_panel_moves_selection` (12570) to `render_panel_clips_left_segments_for_right_badge` (13158).

**Rules**

- Improvements 24 and 28 are in the signatures: a panel has one view (`panel.current`), the picker suspends the whole view, one `TextPanelGeometry` says what each row shows, and each block keeps its own layout. Rust tests often read private fields. Read the same fact from its new place, such as `panel.current.viewport.offset()` for `scroll`. `red/plugin/panel/` has the declarations, and each stub names its Rust line. If a test only makes sense for the old structure, leave it out and say so.
- Expected values come from the Rust tests, never worked out by hand. Each test keeps its name as a sentence, its inputs and all its assertions. Don't weaken one.
- Tests that count work, such as reused layouts, stay.
- The clock comes from a service. Pass a fixed or stepped one, so that no test waits.
- Other jobs write tests of the same package at the same time. All files share the namespace `red.plugin`, so start the names of your private helpers with `row_test_`. Shared helpers of this job go into the `testing_...` file named above.
- Test files read well and stay under 500 lines. If a signature makes a test impossible, don't change it, and say so in your reply.
- The bodies still call `todo.port`. The tests compile now and fail when they run.

**Sources.** Work only from this project, `rust/red`, `rust/vimlet` and Blood's own documentation (`blood guide`, the signature lists). Don't look for other ports of red.
