// Loads one of red's language packs (a native library exporting tree_sitter_NAME) and parses with
// the C tree-sitter runtime. Input is one flat string here; a real binding should read the text
// buffer in chunks through TSInput.
#include <dlfcn.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include "tree_sitter/api.h"

#define PTR(type, h) ((type *)(uintptr_t)(h))
#define HANDLE(p) ((uint64_t)(uintptr_t)(p))

uint64_t gp_open(const uint8_t *path, size_t pn, const uint8_t *sym, size_t sn, uint32_t *abi) {
  char p[1024], s[128];
  if (pn >= sizeof p || sn >= sizeof s) return 0;
  memcpy(p, path, pn); p[pn] = 0;
  memcpy(s, sym, sn); s[sn] = 0;
  void *lib = dlopen(p, RTLD_NOW | RTLD_LOCAL);
  if (!lib) return 0;
  const TSLanguage *(*get)(void) = (const TSLanguage *(*)(void))dlsym(lib, s);
  if (!get) { dlclose(lib); return 0; }
  const TSLanguage *lang = get();
  *abi = ts_language_abi_version(lang);
  return HANDLE(lang);
}

uint64_t gp_parser(uint64_t lang) {
  TSParser *p = ts_parser_new();
  if (ts_parser_set_language(p, PTR(const TSLanguage, lang))) return HANDLE(p);
  ts_parser_delete(p);
  return 0;
}

uint64_t gp_parse(uint64_t parser, uint64_t old, const uint8_t *src, size_t n) {
  return HANDLE(ts_parser_parse_string(PTR(TSParser, parser), PTR(const TSTree, old), (const char *)src, (uint32_t)n));
}

void gp_edit(uint64_t tree, uint32_t start, uint32_t old_end, uint32_t new_end) {
  TSInputEdit e = {start, old_end, new_end, {0, start}, {0, old_end}, {0, new_end}};
  ts_tree_edit(PTR(TSTree, tree), &e);
}

int64_t gp_sexp(uint64_t tree, uint8_t *out, size_t cap) {
  char *s = ts_node_string(ts_tree_root_node(PTR(TSTree, tree)));
  size_t n = strlen(s);
  if (n > cap) n = cap;
  memcpy(out, s, n);
  free(s);
  return (int64_t)n;
}

void gp_tree_delete(uint64_t tree) { ts_tree_delete(PTR(TSTree, tree)); }
