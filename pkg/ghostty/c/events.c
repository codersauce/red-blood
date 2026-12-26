// What a program asks for reaches us through callbacks, in the middle of ghostty_terminal_vt_write. As in the Rust
// crate ghostty-vt, they only put it into a list, which Blood empties after the write. So C never calls Blood.
#include "terminal.h"

// events.blood has the same numbers.
enum { EVENT_REPLY = 1, EVENT_TITLE = 2, EVENT_CLIPBOARD = 3, EVENT_PROGRESS = 4, EVENT_HOLD = 5 };

void gp_reserve(gp_buffer *buffer, size_t more) {
    size_t needed = buffer->length + more;
    if (needed <= buffer->capacity) return;
    size_t capacity = needed < 512 ? 1024 : needed * 2;
    uint8_t *grown = realloc(buffer->bytes, capacity);
    if (!grown) abort();
    buffer->bytes = grown;
    buffer->capacity = capacity;
}

// A record is its kind, a number, the length of its bytes, and the bytes.
static void add(void *owner, uint32_t kind, int32_t number, const void *bytes, size_t length) {
    gp_buffer *events = &((gp_terminal *)owner)->events;
    uint64_t wide = length;
    gp_reserve(events, 16 + length);
    uint8_t *at = events->bytes + events->length;
    memcpy(at, &kind, 4);
    memcpy(at + 4, &number, 4);
    memcpy(at + 8, &wide, 8);
    if (length) memcpy(at + 16, bytes, length);
    events->length += 16 + length;
}

static void on_reply(GhosttyTerminal t, void *owner, const uint8_t *bytes, size_t length) {
    (void)t;
    add(owner, EVENT_REPLY, 0, bytes, length);
}

static void on_title(GhosttyTerminal t, void *owner) {
    GhosttyString title = {0};
    if (ghostty_terminal_get(t, GHOSTTY_TERMINAL_DATA_TITLE, &title) != GHOSTTY_SUCCESS) title.len = 0;
    add(owner, EVENT_TITLE, 0, title.ptr, title.len);
}

// The number is the state, times 256, plus the percentage. 255 stands for none.
static void on_progress(GhosttyTerminal t, void *owner, const GhosttyTerminalProgressReport *report) {
    (void)t;
    add(owner, EVENT_PROGRESS, (int32_t)report->state * 256 + (uint8_t)report->progress, NULL, 0);
}

static void on_hold(GhosttyTerminal t, void *owner, bool held) {
    (void)t;
    add(owner, EVENT_HOLD, held, NULL, 0);
}

// Red only wants text. A program that offers several kinds gets its first text taken.
static void on_clipboard(GhosttyTerminal t, void *owner, const GhosttyClipboardWrite *write) {
    (void)t;
    static const char text[] = "text/plain";
    for (size_t i = 0; i < write->contents_len; i++) {
        const GhosttyClipboardContent *content = &write->contents[i];
        if (content->mime.len < sizeof text - 1 || memcmp(content->mime.ptr, text, sizeof text - 1)) continue;
        add(owner, EVENT_CLIPBOARD, write->location, content->data.ptr, content->data.len);
        break;
    }
    GhosttyClipboardWriteReply reply = {.size = sizeof reply, .result = GHOSTTY_CLIPBOARD_WRITE_RESULT_SUCCESS};
    if (write->reply) write->reply(write, &reply);
}

static GhosttyString on_version(GhosttyTerminal t, void *owner) {
    (void)t;
    const char *version = ((gp_terminal *)owner)->version;
    return (GhosttyString){.ptr = (const uint8_t *)version, .len = strlen(version)};
}

static bool on_size(GhosttyTerminal t, void *owner, GhosttySizeReportSize *out) {
    (void)t;
    *out = ((gp_terminal *)owner)->size;
    return out->columns > 0;
}

static bool on_scheme(GhosttyTerminal t, void *owner, GhosttyColorScheme *out) {
    (void)t;
    int32_t scheme = ((gp_terminal *)owner)->scheme;
    if (scheme >= 0) *out = (GhosttyColorScheme)scheme;
    return scheme >= 0;
}

// The defaults of the Rust crate, which are Ghostty's own answers.
static bool on_attributes(GhosttyTerminal t, void *owner, GhosttyDeviceAttributes *out) {
    (void)t, (void)owner;
    memset(out, 0, sizeof *out);
    out->primary.conformance_level = GHOSTTY_DA_CONFORMANCE_LEVEL_2;
    out->primary.features[0] = GHOSTTY_DA_FEATURE_ANSI_COLOR;
    out->primary.num_features = 1;
    out->secondary.device_type = GHOSTTY_DA_DEVICE_TYPE_VT220;
    out->secondary.firmware_version = 10;
    return true;
}

GhosttyResult gp_listen(gp_terminal *t) {
    const struct { GhosttyTerminalOption option; const void *value; } options[] = {
        {GHOSTTY_TERMINAL_OPT_USERDATA, t},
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
    for (size_t i = 0; i < sizeof options / sizeof *options; i++) {
        GhosttyResult result = ghostty_terminal_set(t->terminal, options[i].option, options[i].value);
        if (result != GHOSTTY_SUCCESS) return result;
    }
    return GHOSTTY_SUCCESS;
}

size_t gp_events_waiting(const gp_terminal *t) { return t->events.length; }

/// Copies the records and forgets them. `out` needs room for gp_events_waiting bytes.
void gp_take_events(gp_terminal *t, uint8_t *out, size_t capacity) {
    if (!t->events.length || capacity < t->events.length) return;
    memcpy(out, t->events.bytes, t->events.length);
    t->events.length = 0;
}
