// Uses every function of c/ the way Blood does, many times over. check-memory runs it with sanitizers and looks for leaks.
#include <assert.h>
#include <stdio.h>
#include "../c/terminal.h"

typedef struct { uint64_t length; int32_t foreground, background; uint32_t look, gap; } cell;
gp_terminal *gp_new(uint16_t, uint16_t, size_t, const uint8_t *, size_t, int32_t *);
void gp_free(gp_terminal *);
void gp_write(gp_terminal *, const uint8_t *, size_t);
int32_t gp_resize(gp_terminal *, uint16_t, uint16_t), gp_scroll_to_bottom(gp_terminal *), gp_scroll_by(gp_terminal *, int64_t);
int32_t gp_scroll_to_row(gp_terminal *, uint64_t), gp_number(const gp_terminal *, int32_t, uint64_t *);
int32_t gp_mode(const gp_terminal *, uint16_t, bool *), gp_set_mode(gp_terminal *, uint16_t, bool);
int32_t gp_set_pull_from_history(gp_terminal *, bool), gp_set_default_colors(gp_terminal *, uint32_t, uint32_t);
void gp_set_light(gp_terminal *, bool);
int32_t gp_palette(const gp_terminal *, bool, uint32_t *, size_t), gp_set_default_palette(gp_terminal *, const uint32_t *, size_t);
size_t gp_events_waiting(const gp_terminal *);
void gp_take_events(gp_terminal *, uint8_t *, size_t), gp_take_text(gp_terminal *, uint8_t *, size_t);
int32_t gp_begin_frame(gp_terminal *), gp_next_row(gp_terminal *), gp_next_cell(gp_terminal *, uint8_t *, size_t, cell *);
int32_t gp_cell_text(const gp_terminal *, uint8_t *, size_t, uint64_t *), gp_end_frame(gp_terminal *, int32_t *, size_t);
int32_t gp_cell_at(const gp_terminal *, uint16_t, uint32_t, uint32_t *, size_t, uint64_t *, bool *);
int32_t gp_has_text(const gp_terminal *, uint16_t, uint32_t, bool *), gp_continues(const gp_terminal *, uint32_t, bool *);
int32_t gp_set_mark(gp_terminal *, uint32_t), gp_mark(const gp_terminal *, uint64_t *);
int32_t gp_format(gp_terminal *, bool, bool, uint64_t *);
int32_t gp_key(gp_terminal *, int32_t, int32_t, uint16_t, uint16_t, uint32_t, const uint8_t *, size_t, uint8_t *, size_t, uint64_t *);
int32_t gp_mouse(gp_terminal *, int32_t, int32_t, uint16_t, uint64_t, uint64_t, bool, uint8_t *, size_t, uint64_t *);
int32_t gp_paste(uint8_t *, size_t, bool, uint8_t *, size_t, uint64_t *), gp_focus(bool, uint8_t *, size_t, uint64_t *);

static uint32_t next(uint32_t *seed) { return *seed = *seed * 1664525u + 1013904223u, *seed >> 8; }

static void write_text(gp_terminal *t, const char *text) { gp_write(t, (const uint8_t *)text, strlen(text)); }

// Buffers of exactly the size that the functions ask for, so that one byte too many is noticed.
static void take(gp_terminal *t, bool text, size_t length) {
    uint8_t *out = malloc(length ? length : 1);
    if (text) gp_take_text(t, out, length); else gp_take_events(t, out, length);
    free(out);
}

static size_t draw(gp_terminal *t) {
    size_t seen = 0;
    int32_t more, cursor[3];
    assert(!gp_begin_frame(t));
    while ((more = gp_next_row(t)) == 1) {
        cell cell;
        uint8_t *text = malloc(4);
        while ((more = gp_next_cell(t, text, 4, &cell)) == 1) {
            if (cell.length > 4) {
                uint8_t *all = malloc(cell.length);
                assert(!gp_cell_text(t, all, cell.length, &cell.length));
                free(all);
            }
            seen += cell.length;
        }
        assert(!more);
        free(text);
    }
    assert(!more);
    more = gp_end_frame(t, cursor, 3);
    assert(!more || more == GHOSTTY_NO_VALUE);
    return seen;
}

static void ask(gp_terminal *t, uint32_t *seed) {
    uint64_t value = 0, total = 0, length = 0;
    uint32_t colors[256], codes[8];
    bool yes;
    for (int what = 0; what < 10; what++) assert(!gp_number(t, what, &value));
    assert(gp_number(t, 99, &value) < 0);
    assert(!gp_number(t, 3, &total) && !gp_mode(t, 2004, &yes) && !gp_set_mode(t, 2026, false));
    uint32_t row = next(seed) % (total + 3);
    (void)gp_cell_at(t, (uint16_t)(next(seed) % 90), row, codes, 8, &length, &yes);
    (void)gp_has_text(t, 0, row, &yes);
    (void)gp_continues(t, row, &yes);
    assert(!gp_palette(t, true, colors, 256) && gp_palette(t, false, colors, 255) < 0 && !gp_palette(t, false, colors, 256));
    assert(!gp_set_default_palette(t, colors, 256) && !gp_set_default_palette(t, NULL, 0) && !gp_set_default_colors(t, 1, 2));
    gp_set_light(t, next(seed) % 2);
    for (int marked = 0; marked < 2; marked++) {
        int32_t result = gp_format(t, !marked, marked, &length);
        assert(!result || (marked && result == GHOSTTY_NO_VALUE));
        take(t, true, length);
    }
    (void)gp_mark(t, &value);
}

static void type(gp_terminal *t, uint32_t *seed) {
    uint8_t *text = malloc(3), out[64];
    uint64_t length;
    memcpy(text, "\xe2\x82\xac", 3);
    assert(!gp_key(t, 1, (int32_t)(next(seed) % 146), next(seed) % 16, 0, 0x20ac, text, 3, out, sizeof out, &length));
    int32_t result = gp_key(t, 1, 20, 2, 0, 'a', text, 0, out, 0, &length);
    assert(!result || result == GHOSTTY_OUT_OF_SPACE);
    assert(!gp_mouse(t, (int32_t)(next(seed) % 3), (int32_t)(next(seed) % 6), 0, next(seed) % 300, 3, false, out, sizeof out, &length));
    assert(!gp_paste(text, 3, true, out, sizeof out, &length) && !gp_focus(true, out, sizeof out, &length));
    free(text);
}

static const char *const pieces[] = {
    "a longer text that wraps around the edge", "\r\n", "\x1b[31m", "日本", "e\u0301\u0301\u0301\u0301", "\x1b[?1049h", "\x1b[?1049l", "\x1b[2J",
    "\x1b[3J", "\x1b[H", "\x1b]2;a title\x07", "\x1b[6n", "\x1b[c", "\x1b[>q", "\x1b[18t", "\x1b[?996n", "\x1b]52;c;aGVsbG8=\x07", "\x1b]52;c;?\x07",
    "\x1b]9;4;1;30\x07", "\x1b[?2026h", "\x1b[?2026l", "\x1b[?1003h\x1b[?1006h", "\x1b[>31u", "\x1b[<u", "\033c", "\x1b[", "\xf0\x9f", "\x1b[5S", "\x1b[?2048h",
};

int main(void) {
    uint32_t seed = 7;
    size_t seen = 0;
    int32_t result = 0;
    char version[100];
    memset(version, 'v', sizeof version);
    assert(!gp_new(0, 0, 10, (const uint8_t *)version, 3, &result) && result < 0);
    for (int round = 0; round < 1500; round++) {
        gp_terminal *t = gp_new(1 + next(&seed) % 90, 1 + next(&seed) % 30, next(&seed) % 3 * 50, (const uint8_t *)version, sizeof version, &result);
        assert(t && !result);
        for (int step = 0; step < 30; step++) {
            write_text(t, pieces[next(&seed) % (sizeof pieces / sizeof *pieces)]);
            switch (next(&seed) % 12) {
            case 0: assert(!gp_resize(t, 1 + next(&seed) % 90, 1 + next(&seed) % 30)); break;
            case 1: seen += draw(t); break;
            case 2: ask(t, &seed); break;
            case 3: type(t, &seed); break;
            case 4: take(t, false, gp_events_waiting(t)); break;
            case 5: assert(!gp_set_mark(t, 0) && gp_set_mark(t, 5000) < 0); break;
            case 6: assert(!gp_scroll_by(t, -3) && !gp_scroll_to_row(t, 2) && !gp_scroll_to_bottom(t)); break;
            case 7: assert(!gp_set_pull_from_history(t, false)); break;
            }
        }
        gp_free(t); // often with events, a mark or a text still waiting
    }
    gp_free(NULL);
    printf("1500 terminals opened and freed, %zu bytes drawn\n", seen);
}
