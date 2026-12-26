/*
 * Only for Linux, where package.blood turns every `fmod` in this package into `red_fmod`. So Lua's own files stay as they
 * are.
 *
 * A program needs the glibc in which a function last changed, as the computer that builds it knows it. `fmod` got a new
 * version in glibc 2.38, which only stopped setting `errno`. Nothing here reads that, so this calls the first version.
 * Every glibc still has it. Rust red's releases run from 2.34 on, and tools/linux/needed-glibc fails if the port's don't.
 */
#undef fmod
#include <math.h>

double red_fmod(double x, double y);

#ifdef __GLIBC__
double first_fmod(double x, double y);
#if defined(__x86_64__)
__asm__(".symver first_fmod, fmod@GLIBC_2.2.5");
#elif defined(__aarch64__)
__asm__(".symver first_fmod, fmod@GLIBC_2.17");
#else
#error "Which glibc had the first fmod on this processor?"
#endif
double red_fmod(double x, double y) { return first_fmod(x, y); }
#else
double red_fmod(double x, double y) { return fmod(x, y); }
#endif
