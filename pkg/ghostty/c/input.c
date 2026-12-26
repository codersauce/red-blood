// What keys, the mouse, a paste and the focus send to a program, in the modes that it has set.
#include "terminal.h"

// input.blood and keys of red use these numbers.
_Static_assert(GHOSTTY_KEY_BACKQUOTE == 1 && GHOSTTY_KEY_BACKSLASH == 2 && GHOSTTY_KEY_BRACKET_LEFT == 3 &&
    GHOSTTY_KEY_BRACKET_RIGHT == 4 && GHOSTTY_KEY_COMMA == 5 && GHOSTTY_KEY_DIGIT_0 == 6 && GHOSTTY_KEY_DIGIT_9 == 15 &&
    GHOSTTY_KEY_EQUAL == 16 && GHOSTTY_KEY_A == 20 && GHOSTTY_KEY_Z == 45 && GHOSTTY_KEY_MINUS == 46 &&
    GHOSTTY_KEY_PERIOD == 47 && GHOSTTY_KEY_QUOTE == 48 && GHOSTTY_KEY_SEMICOLON == 49 && GHOSTTY_KEY_SLASH == 50, "keys");
_Static_assert(GHOSTTY_KEY_BACKSPACE == 53 && GHOSTTY_KEY_CONTEXT_MENU == 55 && GHOSTTY_KEY_ENTER == 58 &&
    GHOSTTY_KEY_SPACE == 63 && GHOSTTY_KEY_TAB == 64 && GHOSTTY_KEY_DELETE == 68 && GHOSTTY_KEY_END == 69 &&
    GHOSTTY_KEY_HOME == 71 && GHOSTTY_KEY_INSERT == 72 && GHOSTTY_KEY_PAGE_DOWN == 73 && GHOSTTY_KEY_PAGE_UP == 74 &&
    GHOSTTY_KEY_ARROW_DOWN == 75 && GHOSTTY_KEY_ARROW_LEFT == 76 && GHOSTTY_KEY_ARROW_RIGHT == 77 &&
    GHOSTTY_KEY_ARROW_UP == 78 && GHOSTTY_KEY_ESCAPE == 120 && GHOSTTY_KEY_F1 == 121 && GHOSTTY_KEY_F25 == 145, "named keys");
_Static_assert(GHOSTTY_MODS_SHIFT == 1 && GHOSTTY_MODS_CTRL == 2 && GHOSTTY_MODS_ALT == 4 && GHOSTTY_MODS_SUPER == 8, "modifiers");
_Static_assert(GHOSTTY_KEY_ACTION_PRESS == 1 && GHOSTTY_KEY_ACTION_REPEAT == 2, "kinds of key presses");
_Static_assert(GHOSTTY_MOUSE_ACTION_PRESS == 0 && GHOSTTY_MOUSE_ACTION_RELEASE == 1 && GHOSTTY_MOUSE_ACTION_MOTION == 2 &&
    GHOSTTY_MOUSE_BUTTON_LEFT == 1 && GHOSTTY_MOUSE_BUTTON_RIGHT == 2 && GHOSTTY_MOUSE_BUTTON_MIDDLE == 3 &&
    GHOSTTY_MOUSE_BUTTON_FOUR == 4 && GHOSTTY_MOUSE_BUTTON_FIVE == 5, "the mouse");

/// `used` are modifiers that went into the text already, as Shift does for "A". `plain` is the key's character without
/// them, or 0. Writes nothing for a key that sends nothing.
int32_t gp_key(gp_terminal *t, int32_t action, int32_t key, uint16_t modifiers, uint16_t used, uint32_t plain,
    const uint8_t *text, size_t text_length, uint8_t *out, size_t capacity, uint64_t *length) {
    GhosttyOptionAsAlt alt = GHOSTTY_OPTION_AS_ALT_TRUE; // Crossterm has told Alt apart from an Option-typed character
    GhosttyString typed = {.ptr = text_length ? text : NULL, .len = text_length};
    size_t written = 0;
    int32_t result;
    if ((result = ghostty_key_event_set_action(t->key_event, (GhosttyKeyAction)action)) ||
        (result = ghostty_key_event_set_key(t->key_event, (GhosttyKey)key)) ||
        (result = ghostty_key_event_set_mods(t->key_event, modifiers)) ||
        (result = ghostty_key_event_set_consumed_mods(t->key_event, used)) ||
        (result = ghostty_key_event_set_utf8(t->key_event, typed)) ||
        (result = ghostty_key_event_set_unshifted_codepoint(t->key_event, plain)) ||
        (result = ghostty_key_encoder_set_from_terminal(t->key_encoder, t->terminal)) ||
        (result = ghostty_key_encoder_set(t->key_encoder, GHOSTTY_KEY_ENCODER_OPT_MACOS_OPTION_AS_ALT, &alt)))
        return result;
    result = ghostty_key_encoder_encode(t->key_encoder, t->key_event, out, capacity, &written);
    *length = written;
    ghostty_key_event_set_utf8(t->key_event, (GhosttyString){0}); // it only borrows the text
    return result;
}

/// `button` is 0 for a mouse that only moves. Rows and columns count from 0.
int32_t gp_mouse(gp_terminal *t, int32_t action, int32_t button, uint16_t modifiers, uint64_t column, uint64_t row,
    bool is_pressed, uint8_t *out, size_t capacity, uint64_t *length) {
    GhosttyMouseEncoderSize size = {.size = sizeof size, .screen_width = t->size.columns, .screen_height = t->size.rows,
        .cell_width = 1, .cell_height = 1};
    GhosttyMousePosition at = {.x = (float)column + 0.5f, .y = (float)row + 0.5f}; // the middle of the cell
    size_t written = 0;
    int32_t result;
    if ((result = ghostty_mouse_event_set_action(t->mouse_event, (GhosttyMouseAction)action)) ||
        (result = button ? ghostty_mouse_event_set_button(t->mouse_event, (GhosttyMouseButton)button)
                         : ghostty_mouse_event_clear_button(t->mouse_event)) ||
        (result = ghostty_mouse_event_set_mods(t->mouse_event, modifiers)) ||
        (result = ghostty_mouse_event_set_position(t->mouse_event, at)) ||
        (result = ghostty_mouse_encoder_set_from_terminal(t->mouse_encoder, t->terminal)) ||
        (result = ghostty_mouse_encoder_set(t->mouse_encoder, GHOSTTY_MOUSE_ENCODER_OPT_SIZE, &size)) ||
        (result = ghostty_mouse_encoder_set(t->mouse_encoder, GHOSTTY_MOUSE_ENCODER_OPT_ANY_BUTTON_PRESSED, &is_pressed)))
        return result;
    result = ghostty_mouse_encoder_encode(t->mouse_encoder, t->mouse_event, out, capacity, &written);
    *length = written;
    return result;
}

/// Changes `text`. The brackets need 12 more bytes than the text has.
int32_t gp_paste(uint8_t *text, size_t text_length, bool bracketed, uint8_t *out, size_t capacity, uint64_t *length) {
    size_t written = 0;
    int32_t result = ghostty_paste_encode((char *)text, text_length, bracketed, out, capacity, &written);
    *length = written;
    return result;
}

int32_t gp_focus(bool gained, uint8_t *out, size_t capacity, uint64_t *length) {
    size_t written = 0;
    int32_t result = ghostty_focus_encode(gained ? GHOSTTY_FOCUS_GAINED : GHOSTTY_FOCUS_LOST, out, capacity, &written);
    *length = written;
    return result;
}
