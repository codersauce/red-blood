// Opening and freeing a terminal, writing to it, and asking for numbers, modes and colors.
#include "terminal.h"

void gp_free(gp_terminal *t) {
    if (!t) return;
    ghostty_mouse_event_free(t->mouse_event);
    ghostty_mouse_encoder_free(t->mouse_encoder);
    ghostty_key_event_free(t->key_event);
    ghostty_key_encoder_free(t->key_encoder);
    ghostty_render_state_row_cells_free(t->cells);
    ghostty_render_state_row_iterator_free(t->rows);
    ghostty_render_state_free(t->render);
    ghostty_tracked_grid_ref_free(t->mark);
    ghostty_terminal_free(t->terminal);
    free(t->events.bytes);
    free(t->text.bytes);
    free(t);
}

/// `lines` of history are what counts, so there's no limit in bytes, except that 0 lines keep nothing.
static GhosttyResult limit_history(gp_terminal *t, size_t lines) {
    size_t bytes = lines ? SIZE_MAX : 0;
    GhosttyResult result = ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_BYTES, &bytes);
    if (result) return result;
    return ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_SCROLLBACK_MAX_LINES, &lines);
}

/// Pixels are unknown to red, so every cell counts as one.
int32_t gp_resize(gp_terminal *t, uint16_t cols, uint16_t rows) {
    t->size = (GhosttySizeReportSize){.rows = rows, .columns = cols, .cell_width = 1, .cell_height = 1};
    return ghostty_terminal_resize(t->terminal, cols, rows, 1, 1);
}

static GhosttyResult open_parts(gp_terminal *t, uint16_t cols, uint16_t rows, size_t lines) {
    GhosttyTerminalModeConfig graphemes = {.mode = GHOSTTY_MODE_GRAPHEME_CLUSTER, .value = true};
    GhosttyResult result;
    if ((result = ghostty_terminal_new(NULL, &t->terminal, cols, rows))) return result;
    if ((result = gp_listen(t))) return result;
    if ((result = ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_MODE_DEFAULT, &graphemes))) return result;
    if ((result = limit_history(t, lines))) return result;
    if ((result = gp_resize(t, cols, rows))) return result; // so that programs hear the size when they ask
    if ((result = ghostty_render_state_new(NULL, &t->render))) return result;
    if ((result = ghostty_render_state_row_iterator_new(NULL, &t->rows))) return result;
    if ((result = ghostty_render_state_row_cells_new(NULL, &t->cells))) return result;
    if ((result = ghostty_key_encoder_new(NULL, &t->key_encoder))) return result;
    if ((result = ghostty_key_event_new(NULL, &t->key_event))) return result;
    if ((result = ghostty_mouse_encoder_new(NULL, &t->mouse_encoder))) return result;
    return ghostty_mouse_event_new(NULL, &t->mouse_event);
}

/// `version` is what programs hear when they ask, cut after 63 bytes. NULL and an error in `result` if it fails.
gp_terminal *gp_new(uint16_t cols, uint16_t rows, size_t lines, const uint8_t *version, size_t length, int32_t *result) {
    gp_terminal *t = calloc(1, sizeof *t);
    if (!t) abort();
    t->scheme = -1;
    memcpy(t->version, version, length < sizeof t->version ? length : sizeof t->version - 1);
    *result = open_parts(t, cols, rows, lines);
    if (!*result) return t;
    gp_free(t);
    return NULL;
}

void gp_write(gp_terminal *t, const uint8_t *bytes, size_t length) {
    ghostty_terminal_vt_write(t->terminal, bytes, length);
}

int32_t gp_scroll_to_bottom(gp_terminal *t) {
    GhosttyTerminalScrollViewport to = {.tag = GHOSTTY_TERMINAL_SCROLL_VIEWPORT_BOTTOM};
    return ghostty_terminal_scroll_viewport(t->terminal, to);
}

int32_t gp_scroll_by(gp_terminal *t, int64_t lines) {
    GhosttyTerminalScrollViewport to = {.tag = GHOSTTY_TERMINAL_SCROLL_VIEWPORT_DELTA, .value.delta = (intptr_t)lines};
    return ghostty_terminal_scroll_viewport(t->terminal, to);
}

int32_t gp_scroll_to_row(gp_terminal *t, uint64_t row) {
    GhosttyTerminalScrollViewport to = {.tag = GHOSTTY_TERMINAL_SCROLL_VIEWPORT_ROW, .value.row = (size_t)row};
    return ghostty_terminal_scroll_viewport(t->terminal, to);
}

// terminal.blood has the same numbers.
enum { CURSOR_COLUMN, CURSOR_ROW, ROWS, TOTAL_ROWS, FIRST_VISIBLE_ROW, ON_OTHER_SCREEN, CURSOR_VISIBLE, WANTS_MOUSE,
       AT_BOTTOM, KEYBOARD_FLAGS };

int32_t gp_number(const gp_terminal *t, int32_t what, uint64_t *out) {
    GhosttyTerminalScrollbar scrollbar = {0};
    GhosttyTerminalScreen screen = GHOSTTY_TERMINAL_SCREEN_PRIMARY;
    uint16_t cells = 0;
    uint8_t flags = 0;
    size_t rows = 0;
    bool yes = false;
    int32_t result = GHOSTTY_INVALID_VALUE;
#define GET(DATA, VALUE, ANSWER) \
    result = ghostty_terminal_get(t->terminal, GHOSTTY_TERMINAL_DATA_##DATA, &VALUE); \
    *out = (uint64_t)(ANSWER); \
    break
    switch (what) {
    case CURSOR_COLUMN: GET(CURSOR_X, cells, cells);
    case CURSOR_ROW: GET(CURSOR_Y, cells, cells);
    case ROWS: GET(ROWS, cells, cells);
    case TOTAL_ROWS: GET(TOTAL_ROWS, rows, rows);
    case FIRST_VISIBLE_ROW: GET(SCROLLBAR, scrollbar, scrollbar.offset);
    case ON_OTHER_SCREEN: GET(ACTIVE_SCREEN, screen, screen == GHOSTTY_TERMINAL_SCREEN_ALTERNATE);
    case CURSOR_VISIBLE: GET(CURSOR_VISIBLE, yes, yes);
    case WANTS_MOUSE: GET(MOUSE_TRACKING, yes, yes);
    case AT_BOTTOM: GET(VIEWPORT_ACTIVE, yes, yes);
    case KEYBOARD_FLAGS: GET(KITTY_KEYBOARD_FLAGS, flags, flags);
    }
#undef GET
    return result;
}

int32_t gp_mode(const gp_terminal *t, uint16_t number, bool *out) {
    GhosttyTerminalModeConfig mode = {.mode = ghostty_mode_new(number, false)};
    int32_t result = ghostty_terminal_get(t->terminal, GHOSTTY_TERMINAL_DATA_MODE, &mode);
    *out = mode.value;
    return result;
}

int32_t gp_set_mode(gp_terminal *t, uint16_t number, bool value) {
    GhosttyTerminalModeConfig mode = {.mode = ghostty_mode_new(number, false), .value = value};
    return ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_MODE, &mode);
}

/// Whether a taller window may take rows back out of the history.
int32_t gp_set_pull_from_history(gp_terminal *t, bool allowed) {
    return ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_RESIZE_PULL_SCROLLBACK, &allowed);
}

void gp_set_light(gp_terminal *t, bool light) {
    t->scheme = light ? GHOSTTY_COLOR_SCHEME_LIGHT : GHOSTTY_COLOR_SCHEME_DARK;
}

static GhosttyColorRgb rgb(uint32_t color) {
    return (GhosttyColorRgb){.r = (uint8_t)(color >> 16), .g = (uint8_t)(color >> 8), .b = (uint8_t)color};
}

static uint32_t number(GhosttyColorRgb color) {
    return (uint32_t)color.r << 16 | (uint32_t)color.g << 8 | color.b;
}

int32_t gp_set_default_colors(gp_terminal *t, uint32_t foreground, uint32_t background) {
    GhosttyColorRgb front = rgb(foreground), back = rgb(background);
    int32_t result = ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_COLOR_FOREGROUND, &front);
    if (result) return result;
    return ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_COLOR_BACKGROUND, &back);
}

/// `out` gets 256 colors: Ghostty's or the theme's, or what the program has made of them.
int32_t gp_palette(const gp_terminal *t, bool changed_by_program, uint32_t *out, size_t capacity) {
    GhosttyColorRgb colors[256] = {0};
    if (capacity < 256) return GHOSTTY_INVALID_VALUE;
    int32_t result = ghostty_terminal_get(t->terminal,
        changed_by_program ? GHOSTTY_TERMINAL_DATA_COLOR_PALETTE : GHOSTTY_TERMINAL_DATA_COLOR_PALETTE_DEFAULT, colors);
    for (size_t i = 0; i < 256; i++) out[i] = number(colors[i]);
    return result;
}

/// 256 colors, or none for Ghostty's own.
int32_t gp_set_default_palette(gp_terminal *t, const uint32_t *colors, size_t length) {
    GhosttyColorRgb all[256];
    if (length != 0 && length != 256) return GHOSTTY_INVALID_VALUE;
    for (size_t i = 0; i < length; i++) all[i] = rgb(colors[i]);
    return ghostty_terminal_set(t->terminal, GHOSTTY_TERMINAL_OPT_COLOR_PALETTE, length ? all : NULL);
}
