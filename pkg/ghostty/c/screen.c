// Reading a terminal: whole frames, single cells and rows, a mark that moves along, and everything as text.
#include "terminal.h"

// drawing.blood has the same numbers.
enum { BOLD = 1, ITALIC = 2, FAINT = 4, INVERSE = 8, INVISIBLE = 16, UNDERLINE = 32, WIDE_TAIL = 64 };

typedef struct {
    uint64_t length;    // of the whole text, even if it didn't fit
    int32_t foreground; // below 0 where the theme decides
    int32_t background;
    uint32_t look;
    uint32_t gap;
} gp_cell;

/// Starts a frame. Then gp_next_row, and gp_next_cell for each row, and gp_end_frame.
int32_t gp_begin_frame(gp_terminal *t) {
    int32_t result = ghostty_render_state_update(t->render, t->terminal);
    if (result) return result;
    return ghostty_render_state_get(t->render, GHOSTTY_RENDER_STATE_DATA_ROW_ITERATOR, &t->rows);
}

/// 1 with a row, 0 after the last one.
int32_t gp_next_row(gp_terminal *t) {
    if (!ghostty_render_state_row_iterator_next(t->rows)) return 0;
    int32_t result = ghostty_render_state_row_get(t->rows, GHOSTTY_RENDER_STATE_ROW_DATA_CELLS, &t->cells);
    return result ? result : 1;
}

static int32_t cell_color(const gp_terminal *t, GhosttyRenderStateRowCellsData which, int32_t *out) {
    GhosttyColorRgb color;
    int32_t result = ghostty_render_state_row_cells_get(t->cells, which, &color);
    *out = result ? -1 : color.r << 16 | color.g << 8 | color.b;
    return result == GHOSTTY_NO_VALUE ? GHOSTTY_SUCCESS : result;
}

static int32_t cell_look(const gp_terminal *t, bool is_empty, uint32_t *out) {
    GhosttyStyle style;
    int32_t result = ghostty_render_state_row_cells_get(t->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_STYLE, &style);
    if (result) return result;
    GhosttyStyleFlags flags = style.flags;
    *out = (flags & GHOSTTY_STYLE_FLAG_BOLD ? BOLD : 0) | (flags & GHOSTTY_STYLE_FLAG_ITALIC ? ITALIC : 0) |
           (flags & GHOSTTY_STYLE_FLAG_FAINT ? FAINT : 0) | (flags & GHOSTTY_STYLE_FLAG_INVERSE ? INVERSE : 0) |
           (flags & GHOSTTY_STYLE_FLAG_INVISIBLE ? INVISIBLE : 0) | (flags & GHOSTTY_STYLE_UNDERLINE_MASK ? UNDERLINE : 0);
    if (!is_empty) return GHOSTTY_SUCCESS;
    GhosttyCell raw = 0;
    GhosttyCellWide wide = GHOSTTY_CELL_WIDE_NARROW;
    if ((result = ghostty_render_state_row_cells_get(t->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_RAW, &raw))) return result;
    if ((result = ghostty_cell_get(raw, GHOSTTY_CELL_DATA_WIDE, &wide))) return result;
    if (wide == GHOSTTY_CELL_WIDE_SPACER_TAIL) *out |= WIDE_TAIL;
    return GHOSTTY_SUCCESS;
}

/// The text of the cell that gp_next_cell found. `length` is what it needs, also when it doesn't fit.
int32_t gp_cell_text(const gp_terminal *t, uint8_t *out, size_t capacity, uint64_t *length) {
    GhosttyBuffer text = {.ptr = out, .cap = capacity};
    int32_t result = ghostty_render_state_row_cells_get(t->cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_UTF8, &text);
    *length = text.len;
    return result;
}

/// 1 with a cell, 0 after the last one of the row. If its length is above `capacity`, ask gp_cell_text again.
int32_t gp_next_cell(gp_terminal *t, uint8_t *out, size_t capacity, gp_cell *cell) {
    if (!ghostty_render_state_row_cells_next(t->cells)) return 0;
    int32_t result = gp_cell_text(t, out, capacity, &cell->length);
    if (result && result != GHOSTTY_OUT_OF_SPACE) return result;
    if ((result = cell_look(t, !cell->length, &cell->look))) return result;
    if ((result = cell_color(t, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_FG_COLOR, &cell->foreground))) return result;
    if ((result = cell_color(t, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_BG_COLOR, &cell->background))) return result;
    return 1;
}

/// `out` gets the column, the row, and the shape: 0 bar, 1 block, 2 underline, 3 hollow. GHOSTTY_NO_VALUE for a hidden cursor.
int32_t gp_end_frame(gp_terminal *t, int32_t *out, size_t capacity) {
    GhosttyRenderStateCursor cursor = GHOSTTY_INIT_SIZED(GhosttyRenderStateCursor);
    int32_t result = ghostty_render_state_get(t->render, GHOSTTY_RENDER_STATE_DATA_CURSOR, &cursor);
    if (result) return result;
    if ((result = ghostty_render_state_clean(t->render))) return result;
    if (!cursor.viewport_has_value || !cursor.visible || capacity < 3) return GHOSTTY_NO_VALUE;
    out[0] = cursor.viewport_x - (cursor.wide_tail && cursor.viewport_x > 0);
    out[1] = cursor.viewport_y;
    out[2] = cursor.visual_style;
    return GHOSTTY_SUCCESS;
}

static int32_t find(const gp_terminal *t, bool in_history, uint16_t x, uint32_t y, GhosttyGridRef *out) {
    GhosttyPoint at = {.tag = in_history ? GHOSTTY_POINT_TAG_SCREEN : GHOSTTY_POINT_TAG_ACTIVE, .value.coordinate = {x, y}};
    return ghostty_terminal_grid_ref(t->terminal, at, out);
}

/// The characters of one cell, and whether it's the empty half of a wide one. Rows count from the start of the history.
int32_t gp_cell_at(const gp_terminal *t, uint16_t x, uint32_t y, uint32_t *out, size_t capacity, uint64_t *length, bool *is_half) {
    GhosttyGridRef at;
    GhosttyCell cell = 0;
    GhosttyCellWide wide = GHOSTTY_CELL_WIDE_NARROW;
    size_t found = 0;
    int32_t result;
    if ((result = find(t, true, x, y, &at))) return result;
    result = ghostty_grid_ref_graphemes(&at, out, capacity, &found);
    *length = found;
    if (result) return result;
    if ((result = ghostty_grid_ref_cell(&at, &cell))) return result;
    if ((result = ghostty_cell_get(cell, GHOSTTY_CELL_DATA_WIDE, &wide))) return result;
    *is_half = wide == GHOSTTY_CELL_WIDE_SPACER_TAIL || wide == GHOSTTY_CELL_WIDE_SPACER_HEAD;
    return GHOSTTY_SUCCESS;
}

/// Whether a cell of the screen, without the history, has text.
int32_t gp_has_text(const gp_terminal *t, uint16_t x, uint32_t y, bool *out) {
    GhosttyGridRef at;
    GhosttyCell cell = 0;
    int32_t result;
    if ((result = find(t, false, x, y, &at))) return result;
    if ((result = ghostty_grid_ref_cell(&at, &cell))) return result;
    return ghostty_cell_get(cell, GHOSTTY_CELL_DATA_HAS_TEXT, out);
}

/// Whether output wrapped onto this row from the one above. Rows count from the start of the history.
int32_t gp_continues(const gp_terminal *t, uint32_t y, bool *out) {
    GhosttyGridRef at;
    GhosttyRow row = 0;
    int32_t result;
    if ((result = find(t, true, 0, y, &at))) return result;
    if ((result = ghostty_grid_ref_row(&at, &row))) return result;
    return ghostty_row_get(row, GHOSTTY_ROW_DATA_WRAP_CONTINUATION, out);
}

/// Marks the start of a row of the screen. The mark moves along with its text, and replaces the last one.
int32_t gp_set_mark(gp_terminal *t, uint32_t y) {
    GhosttyPoint at = {.tag = GHOSTTY_POINT_TAG_ACTIVE, .value.coordinate = {0, y}};
    GhosttyTrackedGridRef mark = NULL;
    int32_t result = ghostty_terminal_grid_ref_track(t->terminal, at, &mark);
    if (result) return result;
    ghostty_tracked_grid_ref_free(t->mark);
    t->mark = mark;
    return GHOSTTY_SUCCESS;
}

/// The marked row, counted from the start of the history. GHOSTTY_NO_VALUE without a mark, or when its text is gone.
int32_t gp_mark(const gp_terminal *t, uint64_t *row) {
    GhosttyPointCoordinate at = {0};
    if (!t->mark) return GHOSTTY_NO_VALUE;
    int32_t result = ghostty_tracked_grid_ref_point(t->mark, GHOSTTY_POINT_TAG_SCREEN, &at);
    *row = at.y;
    return result;
}

// From the mark to the last cell.
static int32_t select_marked(const gp_terminal *t, GhosttyFormatter formatter) {
    GhosttySelection marked = {.rectangle = false};
    size_t total = 0;
    int32_t result;
    if (!t->mark) return GHOSTTY_NO_VALUE;
    if ((result = ghostty_tracked_grid_ref_snapshot(t->mark, &marked.start))) return result;
    if ((result = ghostty_terminal_get(t->terminal, GHOSTTY_TERMINAL_DATA_TOTAL_ROWS, &total))) return result;
    if ((result = find(t, true, (uint16_t)(t->size.columns - 1), (uint32_t)(total ? total - 1 : 0), &marked.end))) return result;
    return ghostty_formatter_set(formatter, GHOSTTY_FORMATTER_OPT_SELECTION, &marked);
}

static int32_t format_into(gp_buffer *text, GhosttyFormatter formatter) {
    text->length = 0;
    gp_reserve(text, 1);
    int32_t result = ghostty_formatter_format_buf(formatter, text->bytes, text->capacity, &text->length);
    if (result != GHOSTTY_OUT_OF_SPACE) return result;
    size_t needed = text->length;
    text->length = 0;
    gp_reserve(text, needed);
    return ghostty_formatter_format_buf(formatter, text->bytes, text->capacity, &text->length);
}

/// Writes all text, or what follows the mark, with wrapped rows joined. `length` bytes wait for gp_take_text.
int32_t gp_format(gp_terminal *t, bool with_styles, bool from_mark, uint64_t *length) {
    GhosttyFormatterFormat format = with_styles ? GHOSTTY_FORMATTER_FORMAT_VT : GHOSTTY_FORMATTER_FORMAT_PLAIN;
    GhosttyFormatterExtras none = 0; // otherwise the text starts with the whole palette
    GhosttyFormatter formatter = NULL;
    bool yes = true;
    int32_t result = ghostty_formatter_terminal_new(NULL, &formatter, t->terminal);
    if (result) return result;
    if (!(result = ghostty_formatter_set(formatter, GHOSTTY_FORMATTER_OPT_EMIT, &format)) &&
        !(result = ghostty_formatter_set(formatter, GHOSTTY_FORMATTER_OPT_UNWRAP, &yes)) &&
        !(result = ghostty_formatter_set(formatter, GHOSTTY_FORMATTER_OPT_TRIM, &yes)) &&
        !(result = ghostty_formatter_set(formatter, GHOSTTY_FORMATTER_OPT_EXTRAS, &none)) &&
        !(result = from_mark ? select_marked(t, formatter) : GHOSTTY_SUCCESS))
        result = format_into(&t->text, formatter);
    ghostty_formatter_free(formatter);
    *length = result ? 0 : t->text.length;
    return result;
}

void gp_take_text(gp_terminal *t, uint8_t *out, size_t capacity) {
    if (t->text.length && capacity >= t->text.length) memcpy(out, t->text.bytes, t->text.length);
    t->text.length = 0;
}
