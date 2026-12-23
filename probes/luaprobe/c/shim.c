// Runs Lua 5.5 for Blood. A script asks the host for something by yielding, so every request
// reaches Blood as plain data and a Lua error never jumps across a Blood function.
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "lauxlib.h"
#include "lua.h"
#include "lualib.h"

typedef struct { lua_State *main; lua_State *turn; } vm;

enum { FINISHED = 0, REQUEST = 1, FAILED = 2 };

static int l_request(lua_State *L) {
  luaL_checkstring(L, 1);
  return lua_yield(L, 1);
}

static void stop_runaway(lua_State *L, lua_Debug *ar) {
  (void)ar;
  luaL_error(L, "instruction budget exceeded");
}

static int32_t report(lua_State *L, int status, uint8_t *out, size_t cap, uint64_t *len) {
  size_t n = 0;
  const char *s = lua_tolstring(L, -1, &n);
  if (!s) n = 0;
  if (n > cap) n = cap;
  if (n) memcpy(out, s, n);
  *len = n;
  return status == LUA_YIELD ? REQUEST : status == LUA_OK ? FINISHED : FAILED;
}

uint64_t probe_open(void) {
  vm *v = calloc(1, sizeof *v);
  v->main = luaL_newstate();
  luaL_openlibs(v->main);
  lua_pushcfunction(v->main, l_request);
  lua_setglobal(v->main, "request");
  return (uint64_t)(uintptr_t)v;
}

void probe_close(uint64_t h) {
  vm *v = (vm *)(uintptr_t)h;
  lua_close(v->main);
  free(v);
}

int32_t probe_start(uint64_t h, const uint8_t *src, size_t n, uint8_t *out, size_t cap, uint64_t *len) {
  vm *v = (vm *)(uintptr_t)h;
  v->turn = lua_newthread(v->main);
  luaL_ref(v->main, LUA_REGISTRYINDEX);
  int status = luaL_loadbuffer(v->turn, (const char *)src, n, "probe");
  if (status != LUA_OK) return report(v->turn, status, out, cap, len);
  lua_sethook(v->turn, stop_runaway, LUA_MASKCOUNT, 50000000);
  int results = 0;
  return report(v->turn, lua_resume(v->turn, v->main, 0, &results), out, cap, len);
}

int32_t probe_resume(uint64_t h, const uint8_t *reply, size_t n, uint8_t *out, size_t cap, uint64_t *len) {
  vm *v = (vm *)(uintptr_t)h;
  lua_settop(v->turn, 0);
  lua_pushlstring(v->turn, (const char *)reply, n);
  int results = 0;
  return report(v->turn, lua_resume(v->turn, v->main, 1, &results), out, cap, len);
}
