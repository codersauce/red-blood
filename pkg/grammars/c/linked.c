// The grammars that Rust red links in, src/highlighter.rs:2437. langpack asks for one by the name of its C function.
#include <stddef.h>
#include <stdint.h>
#include <string.h>

typedef struct TSLanguage TSLanguage;

#define GRAMMARS(X) \
    X(bash) \
    X(blood) \
    X(fish) \
    X(html) \
    X(javascript) \
    X(json) \
    X(lua) \
    X(markdown) \
    X(markdown_inline) \
    X(powershell) \
    X(python) \
    X(rust) \
    X(toml) \
    X(tsx) \
    X(typescript) \
    X(yaml)

#define DECLARE(name) const TSLanguage *tree_sitter_##name(void);
GRAMMARS(DECLARE)

const TSLanguage *lp_linked(const uint8_t *symbol, size_t length) {
#define FIND(name) \
    if (length == sizeof("tree_sitter_" #name) - 1 && !memcmp(symbol, "tree_sitter_" #name, length)) \
        return tree_sitter_##name();
    GRAMMARS(FIND)
    return NULL;
}
