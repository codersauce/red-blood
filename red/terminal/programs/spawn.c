// Session setup for portable-pty/src/unix.rs. Darwin spawn file actions
// can run before setsid. Claim the tty before replacing the fork child.
// Old glibc also needs a child-side chdir. Never run Blood after fork.
#define _GNU_SOURCE
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <spawn.h>
#include <sys/ioctl.h>
#include <unistd.h>
#ifdef __linux__
#include <dlfcn.h>
#endif

struct terminal_spawn {
    const char *path;
    const char *directory;
    char *const *argv;
    char *const *envp;
    const int *extra;
    size_t count;
    int slave;
    int report;
};

static int replace_child(const struct terminal_spawn *s,
                         posix_spawn_file_actions_t *actions,
                         posix_spawnattr_t *attrs, const sigset_t *defaults) {
    if (setsid() < 0 || ioctl(s->slave, TIOCSCTTY, 0) < 0) return errno;
#ifdef __APPLE__
    (void)defaults;
    // SETEXEC applies the already built actions, signal state and
    // CLOEXEC_DEFAULT in the kernel, without creating another process.
    return posix_spawn(NULL, s->path, actions, attrs, s->argv, s->envp);
#else
    (void)actions;
    (void)attrs;
    if (chdir(s->directory) < 0) return errno;
    for (int fd = 0; fd <= 2; ++fd)
        if (dup2(s->slave, fd) < 0) return errno;
    for (size_t i = 0; i < s->count; ++i) close(s->extra[i]);

    // Do not let inherited editor handlers run between unmasking and execve.
    struct sigaction reset = { .sa_handler = SIG_DFL };
    sigemptyset(&reset.sa_mask);
    for (int sig = 1; sig < NSIG; ++sig) {
        struct sigaction old;
        if (sigaction(sig, NULL, &old) < 0) continue;
        if (sigismember(defaults, sig) ||
            (old.sa_handler != SIG_IGN && old.sa_handler != SIG_DFL))
            if (sigaction(sig, &reset, NULL) < 0) return errno;
    }
    if (sigprocmask(SIG_SETMASK, &reset.sa_mask, NULL) < 0) return errno;
    execve(s->path, s->argv, s->envp);
    return errno;
#endif
}

static int fork_terminal(pid_t *pid, const struct terminal_spawn *s,
                         posix_spawn_file_actions_t *actions, posix_spawnattr_t *attrs) {
    sigset_t all, previous, defaults;
    int error = posix_spawnattr_getsigdefault(attrs, &defaults);
    if (error) return error;
    sigfillset(&all);
    error = pthread_sigmask(SIG_SETMASK, &all, &previous);
    if (error) return error;
    *pid = fork();
    if (*pid == 0) {
        error = replace_child(s, actions, attrs, &defaults);
        // A single int fits atomically into the empty nonblocking pipe.
        while (write(s->report, &error, sizeof(error)) < 0 && errno == EINTR) {}
        _exit(127);
    }
    error = *pid < 0 ? errno : 0;
    pthread_sigmask(SIG_SETMASK, &previous, NULL);
    return error;
}

int red_terminal_spawn(pid_t *pid, posix_spawn_file_actions_t *actions,
                       posix_spawnattr_t *attrs, const char *path, const char *directory,
                       char *const *argv, char *const *envp, const int *extra, size_t count,
                       int slave, int report) {
    struct terminal_spawn s = {path, directory, argv, envp, extra, count, slave, report};
#ifdef __APPLE__
    short flags;
    int error = posix_spawnattr_getflags(attrs, &flags);
    if (!error) error = posix_spawnattr_setflags(attrs,
        (flags & ~POSIX_SPAWN_SETSID) | POSIX_SPAWN_SETEXEC);
    // The unsuffixed replacement requires macOS 26. Keep support for macOS 15.
    if (!error) error = posix_spawn_file_actions_addchdir_np(actions, directory);
    if (error) return error;
#else
    // GLIBC_2.29. A direct reference would prevent startup on 2.27.
    int (*add_dir)(posix_spawn_file_actions_t *, const char *) =
        dlsym(RTLD_DEFAULT, "posix_spawn_file_actions_addchdir_np");
    if (add_dir) {
        int error = add_dir(actions, directory);
        if (error) return error;
        return posix_spawn(pid, path, actions, attrs, argv, envp);
    }
#endif
    return fork_terminal(pid, &s, actions, attrs);
}
