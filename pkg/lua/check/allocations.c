// Fail each allocation in a deterministic VM lifecycle for red/src/plugin/lua.
// Count live blocks too, since Apple ASan does not include LeakSanitizer.
#include "check.h"
#include <stdbool.h>
#include <stdlib.h>

enum { MAX_ALLOCATIONS = 3000, MAX_BLOCK = 128 * 1024 * 1024 };
static size_t live, calls, fail_at;
static bool failed, sustained;

void *red_resize(void *p, size_t n) {
    if (!n) {
        if (p) {
            assert(live);
            --live;
            free(p);
        }
        return NULL;
    }
    assert(n <= MAX_BLOCK && live < 100000);
    if (++calls == fail_at || (fail_at && sustained && failed)) {
        failed = true;
        return NULL;
    }
    if (!p) live++;
    void *result = realloc(p, n);
    assert(result);
    return result;
}

static bool expect(int op, uint64_t target, int expected) {
    int status = invoke(op, target);
    if (failed) fail_at = 0;
    if (status == expected) return true;
    assert(failed && status == RED_MEMORY && !output.length);
    return false;
}

static void conversion(void) {
    // Nested containers, long strings and keys, and reply buffer growth.
    token(RED_ARRAY, 12);
    for (int i = 0; i < 12; i++) {
        token(RED_OBJECT, 1);
        string_in("record-key");
        tag_in(RED_STRING);
        string_in("This string is long enough to require its own allocation in Lua.");
    }
    if (!expect(RED_TO_LUA, 0, RED_OK)) return;
    token(RED_TABLE, at(1));
    if (!expect(RED_FROM_LUA, 0, RED_OK)) return;
    assert(output.bytes[0] == RED_ARRAY && at(1) == 12);
}

static void lifecycle(void) {
    if (!expect(RED_GLOBALS, 0, RED_OK)) return;
    globals = at(0);
    tag_in(1);
    if (!expect(RED_INSTALL_DATA, globals, RED_OK)) return;
    conversion();
    // Grow the registry and the pending-root list while publishing results.
    string_in("local t={}; for i=1,32 do t[i]={i} end; "
              "json.encode(t); json.decode('[]'); coroutine.yield(table.unpack(t)); "
              "error(string.rep('oops',512))");
    string_in("@allocation.lua");
    if (!expect(RED_LOAD, globals, RED_OK)) return;
    uint64_t f = at(0);
    word_in(0);
    if (!expect(RED_START, f, RED_OK)) return;
    assert(at(8) == 32);
    uint64_t thread = at(0);
    word_in(0);
    if (!expect(RED_RESUME, thread, RED_ERROR)) return;
    assert(output.length > 2048);
    string_in("error('synchronous')");
    string_in("@synchronous");
    if (!expect(RED_LOAD, globals, RED_OK)) return;
    f = at(0);
    word_in(0);
    expect(RED_CALL, f, RED_ERROR);
}

static void sweep(void) {
    assert(!live);
    for (size_t index = 1; index <= MAX_ALLOCATIONS; index++) {
        calls = 0;
        failed = false;
        fail_at = index;
        vm = red_lua_open(RED_PAYLOAD_LIMIT, 2000000);
        if (failed) fail_at = 0;
        if (vm) {
            lifecycle();
            fail_at = 0;
            globals = get_root(RED_GLOBALS, 0);
            assert(run_script("return 42", RED_START) == RED_OK && at(17) == 42);
            close_vm();
        } else
            assert(failed);
        assert(!live);
        if (!failed) {
            printf("Injected %zu %s allocation failures\n", index - 1,
                   sustained ? "sustained" : "single");
            return;
        }
    }
    abort();
}

// Lua retries after an emergency collection. Also exercise the unwind
// when memory stays unavailable until the failing operation returns.
void check_allocations(void) {
    sweep();
    sustained = true;
    sweep();
}
