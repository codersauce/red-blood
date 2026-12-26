// One terminal of Ghostty with everything that red asks it: what `Engine` holds in Rust red's session.rs. Blood only
// passes numbers and bytes, so the C compiler checks every struct of Ghostty.
//
// Results are Ghostty's: 0 is fine, below 0 is an error, and -4 (GHOSTTY_NO_VALUE) means there is no answer.
// Only the thread that made a terminal may use it.
#ifndef GP_TERMINAL_H
#define GP_TERMINAL_H
#include <ghostty/vt.h>
#include <stdlib.h>
#include <string.h>

typedef struct {
    uint8_t *bytes;
    size_t length, capacity;
} gp_buffer;

typedef struct {
    GhosttyTerminal terminal;
    GhosttyRenderState render;
    GhosttyRenderStateRowIterator rows;
    GhosttyRenderStateRowCells cells;
    GhosttyKeyEncoder key_encoder;
    GhosttyKeyEvent key_event;
    GhosttyMouseEncoder mouse_encoder;
    GhosttyMouseEvent mouse_event;
    GhosttyTrackedGridRef mark; // NULL without one
    gp_buffer events;           // what callbacks reported since the last gp_take_events
    gp_buffer text;             // what the last gp_format wrote
    GhosttySizeReportSize size;
    int32_t scheme; // below 0 while nobody has set one
    char version[64];
} gp_terminal;

/// Makes room for `more` bytes. Without memory the program ends, as Rust and Blood do.
void gp_reserve(gp_buffer *buffer, size_t more);

/// Lets Ghostty report what a program asks for into t->events.
GhosttyResult gp_listen(gp_terminal *t);
#endif
