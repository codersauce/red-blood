// Build the same amalgamation as the Rust tree-sitter crate.
// Include our declarations here so native builds also check the boundary.
#include "langpack.h"
#include "../../../third_party/tree-sitter/src/lib.c"
