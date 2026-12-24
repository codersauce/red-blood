// The home folder of the account, which Blood can't look up.
#include <pwd.h>
#include <stdlib.h>
#include <unistd.h>

// A cron job can start without HOME. Set it once, before any thread exists. Every later lookup then finds it.
void red_set_missing_home(void) {
    if (getenv("HOME")) return;
    struct passwd *account = getpwuid(getuid());
    if (account && account->pw_dir) setenv("HOME", account->pw_dir, 1);
}
