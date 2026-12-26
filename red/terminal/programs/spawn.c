// Darwin session setup from portable-pty/src/unix.rs. Some Darwin versions
// cannot claim a controlling terminal with POSIX_SPAWN_SETSID and addopen.
// Only native code runs between fork and POSIX_SPAWN_SETEXEC.
#include <errno.h>
#include <pthread.h>
#include <signal.h>
#include <spawn.h>
#include <sys/ioctl.h>
#include <sys/wait.h>
#include <unistd.h>

// Both pipe ends are already close-on-exec. This function owns them on
// every path. Success transfers the waitable child to the terminal worker.
int red_terminal_spawn(pid_t *pid, posix_spawn_file_actions_t *actions,
                       posix_spawnattr_t *attrs, const char *path,
                       char *const *argv, char *const *envp,
                       int slave, int reader, int writer) {
    sigset_t all, previous;
    sigfillset(&all);
    int error = pthread_sigmask(SIG_SETMASK, &all, &previous);
    if (!error) {
        *pid = fork();
        if (*pid == 0) {
            close(reader);
            if (setsid() < 0 || ioctl(slave, TIOCSCTTY, 0) < 0)
                error = errno;
            else
                error = posix_spawn(NULL, path, actions, attrs, argv, envp);
            // One errno fits in an atomic pipe write. Exec closes the writer.
            while (write(writer, &error, sizeof(error)) < 0 && errno == EINTR) {}
            _exit(127);
        }
        if (*pid < 0) error = errno;
        pthread_sigmask(SIG_SETMASK, &previous, NULL);
    }
    close(writer);
    if (!error) {
        size_t used = 0;
        while (used < sizeof(error)) {
            ssize_t n = read(reader, (char *)&error + used, sizeof(error) - used);
            if (n < 0 && errno == EINTR) continue;
            if (n <= 0) {
                if (n < 0) error = errno;
                else if (used) error = EIO;
                break;
            }
            used += (size_t)n;
        }
        if (error)
            while (waitpid(*pid, NULL, 0) < 0 && errno == EINTR) {}
    }
    close(reader);
    return error;
}
