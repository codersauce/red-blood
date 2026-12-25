// Ghostty reports what a program asks for through callbacks, in the middle of ghostty_terminal_vt_write. As in the
// Rust crate ghostty-vt, they only put it into a queue, which Blood empties after the write. So C never calls Blood.
#include <ghostty/vt.h>
#include <stdlib.h>
#include <string.h>

enum { EVENT_REPLY = 1, EVENT_TITLE = 2, EVENT_CLIPBOARD = 3, EVENT_PROGRESS = 4, EVENT_HOLD = 5 };

typedef struct {
    uint8_t *bytes;
    size_t length, capacity;
    uint32_t lost; // events that found no memory
    GhosttySizeReportSize size;
    GhosttyColorScheme scheme;
    char version[64];
} Events;

// A record is its kind, a number, the length of its bytes, and the bytes.
static void add(Events *events, uint32_t kind, int32_t number, const void *bytes, size_t length) {
    size_t needed = events->length + 16 + length;
    if (needed > events->capacity) {
        size_t capacity = needed * 2;
        uint8_t *grown = realloc(events->bytes, capacity);
        if (!grown) { events->lost++; return; }
        events->bytes = grown;
        events->capacity = capacity;
    }
    uint8_t *at = events->bytes + events->length;
    uint64_t wide = length;
    memcpy(at, &kind, 4);
    memcpy(at + 4, &number, 4);
    memcpy(at + 8, &wide, 8);
    if (length) memcpy(at + 16, bytes, length);
    events->length = needed;
}

static void on_reply(GhosttyTerminal t, void *events, const uint8_t *bytes, size_t length) {
    (void)t;
    add(events, EVENT_REPLY, 0, bytes, length);
}

static void on_title(GhosttyTerminal t, void *events) {
    GhosttyString title = {0};
    if (ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_TITLE, &title) == GHOSTTY_SUCCESS)
        add(events, EVENT_TITLE, 0, title.ptr, title.len);
}

static void on_progress(GhosttyTerminal t, void *events, const GhosttyTerminalProgressReport *report) {
    (void)t;
    add(events, EVENT_PROGRESS, report->state * 256 + (uint8_t)report->progress, NULL, 0);
}

static void on_hold(GhosttyTerminal t, void *events, bool held) {
    (void)t;
    add(events, EVENT_HOLD, held, NULL, 0);
}

static void on_clipboard(GhosttyTerminal t, void *events, const GhosttyClipboardWrite *write) {
    (void)t;
    for (size_t i = 0; i < write->contents_len; i++)
        if (write->contents[i].mime.len >= 10 && !memcmp(write->contents[i].mime.ptr, "text/plain", 10)) {
            add(events, EVENT_CLIPBOARD, write->location, write->contents[i].data.ptr, write->contents[i].data.len);
            break;
        }
    GhosttyClipboardWriteReply reply = {.size = sizeof reply, .result = GHOSTTY_CLIPBOARD_WRITE_RESULT_SUCCESS};
    if (write->reply) write->reply(write, &reply);
}

static GhosttyString on_version(GhosttyTerminal t, void *events) {
    (void)t;
    const char *version = ((Events *)events)->version;
    return (GhosttyString){.ptr = (const uint8_t *)version, .len = strlen(version)};
}

static bool on_size(GhosttyTerminal t, void *events, GhosttySizeReportSize *out) {
    (void)t;
    *out = ((Events *)events)->size;
    return true;
}

static bool on_scheme(GhosttyTerminal t, void *events, GhosttyColorScheme *out) {
    (void)t;
    *out = ((Events *)events)->scheme;
    return true;
}

static bool on_attributes(GhosttyTerminal t, void *events, GhosttyDeviceAttributes *out) {
    (void)t, (void)events;
    memset(out, 0, sizeof *out);
    out->primary.conformance_level = GHOSTTY_DA_CONFORMANCE_LEVEL_2;
    out->primary.features[0] = GHOSTTY_DA_FEATURE_ANSI_COLOR;
    out->primary.num_features = 1;
    out->secondary.device_type = GHOSTTY_DA_DEVICE_TYPE_VT220;
    out->secondary.firmware_version = 10;
    return true;
}

/// Listens to a terminal. Free the terminal first, then this. 0 if there's no memory or Ghostty refuses an option.
Events *gp_events_new(GhosttyTerminal t, const uint8_t *version, size_t length) {
    Events *events = calloc(1, sizeof *events);
    if (!events) return NULL;
    memcpy(events->version, version, length < 63 ? length : 63);
    events->scheme = GHOSTTY_COLOR_SCHEME_DARK;
    const struct { GhosttyTerminalOption option; const void *value; } options[] = {
        {GHOSTTY_TERMINAL_OPT_USERDATA, events},
        {GHOSTTY_TERMINAL_OPT_WRITE_PTY, (const void *)on_reply},
        {GHOSTTY_TERMINAL_OPT_TITLE_CHANGED, (const void *)on_title},
        {GHOSTTY_TERMINAL_OPT_PROGRESS_REPORT, (const void *)on_progress},
        {GHOSTTY_TERMINAL_OPT_RENDER_HOLD, (const void *)on_hold},
        {GHOSTTY_TERMINAL_OPT_CLIPBOARD_WRITE, (const void *)on_clipboard},
        {GHOSTTY_TERMINAL_OPT_XTVERSION, (const void *)on_version},
        {GHOSTTY_TERMINAL_OPT_SIZE, (const void *)on_size},
        {GHOSTTY_TERMINAL_OPT_COLOR_SCHEME, (const void *)on_scheme},
        {GHOSTTY_TERMINAL_OPT_DEVICE_ATTRIBUTES, (const void *)on_attributes},
    };
    for (size_t i = 0; i < sizeof options / sizeof *options; i++)
        if (ghostty_terminal_set(t, options[i].option, options[i].value) != GHOSTTY_SUCCESS) {
            ghostty_terminal_set(t, GHOSTTY_TERMINAL_OPT_USERDATA, NULL);
            free(events);
            return NULL;
        }
    return events;
}

void gp_events_free(Events *events) {
    if (events) free(events->bytes);
    free(events);
}

void gp_events_set_size(Events *events, uint16_t cols, uint16_t rows) {
    events->size = (GhosttySizeReportSize){.rows = rows, .columns = cols, .cell_width = 1, .cell_height = 1};
}

size_t gp_events_waiting(const Events *events) { return events->length; }

/// Copies the records and forgets them. The buffer must have room for gp_events_waiting bytes.
void gp_events_take(Events *events, uint8_t *out, size_t capacity) {
    if (capacity < events->length) return;
    memcpy(out, events->bytes, events->length);
    events->length = 0;
}

int32_t gp_cell_text(GhosttyRenderStateRowCells cells, uint8_t *out, size_t capacity, size_t *length) {
    GhosttyBuffer text = {.ptr = out, .cap = capacity};
    int32_t result = ghostty_render_state_row_cells_get(cells, GHOSTTY_RENDER_STATE_ROW_CELLS_DATA_GRAPHEMES_UTF8, &text);
    *length = text.len;
    return result;
}

/// The layouts that Blood declares by itself, to compare: sizeof and one telling offset each.
void gp_layouts(uint64_t *out, size_t count) {
    const uint64_t sizes[] = {
        sizeof(GhosttyPoint), offsetof(GhosttyPoint, value), sizeof(GhosttyTerminalScrollViewport),
        sizeof(GhosttyGridRef), sizeof(GhosttySelection), offsetof(GhosttySelection, end), sizeof(GhosttyStyle),
        offsetof(GhosttyStyle, flags), sizeof(GhosttyRenderStateCursor), offsetof(GhosttyRenderStateCursor, visual_style),
        sizeof(GhosttyTerminalModeConfig), sizeof(GhosttyTerminalScrollbar), sizeof(GhosttyMouseEncoderSize),
        sizeof(GhosttyBuffer), sizeof(GhosttyMousePosition), sizeof(GhosttyRenderStateData),
    };
    for (size_t i = 0; i < count && i < sizeof sizes / sizeof *sizes; i++) out[i] = sizes[i];
}
