/*
 * Every C file of this package starts with this one on Linux (`-include` in package.blood), so that Lua's own files stay
 * as they are.
 *
 * A program needs the glibc in which a function last changed, as the computer that builds it knows it. `fmod` got a new
 * version in glibc 2.38, which only stopped setting `errno`. Nothing here reads that, so this asks for the first version.
 * Every glibc still has it. Rust red's releases run from 2.34 on, and tools/linux/needed-glibc fails if the port's don't.
 */
#include <features.h> /* says whether this is glibc */

#ifdef __GLIBC__
#if defined(__x86_64__)
__asm__(".symver fmod, fmod@GLIBC_2.2.5");
#elif defined(__aarch64__)
__asm__(".symver fmod, fmod@GLIBC_2.17");
#endif
#endif
