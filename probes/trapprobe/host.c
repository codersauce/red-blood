#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include "core.h"
int main(void) {
  uint8_t text[3] = {10, 20, 30};
  printf("ok step=%u\n", core_step(text, 3, 1));
  uint8_t r = core_step(text, 3, 9);
  printf("trapped step returned %u, code=%d msg=%s\n", r, (int)blood_last_trap_code(), blood_last_trap_msg());
  printf("still alive: len=%llu step=%u\n", (unsigned long long)core_text_len(text, 3), core_step(text, 3, 2));
  return 0;
}
