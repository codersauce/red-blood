// Unix calls for lib.rs and freedesktop.rs missing from Blood's Fs service.
// The destination check must be part of the rename, even for directories.
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

int red_trash_move(const char *source, const char *destination) {
#ifdef __APPLE__
    return renamex_np(source, destination, RENAME_EXCL);
#else
    return renameat2(AT_FDCWD, source, AT_FDCWD, destination, RENAME_NOREPLACE);
#endif
}

int red_trash_realpath(const char *path, unsigned char *out, size_t capacity) {
    char resolved[PATH_MAX];
    if (!realpath(path, resolved)) return -1;
    size_t length = strlen(resolved);
    if (length > capacity) {
        errno = ENAMETOOLONG;
        return -1;
    }
    memcpy(out, resolved, length);
    return (int)length;
}

int red_trash_message(int code, unsigned char *out, size_t capacity) {
    return snprintf((char *)out, capacity, "%s", strerror(code));
}
