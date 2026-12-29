/* A line for the journal is written while other threads close and open files: it must neither take away
   one of the program's nor be seen among them. */
#include "show.h"
#include <fcntl.h>
#include <pthread.h>
#include <sys/wait.h>

static volatile int is_done;
static int null, lost, strange;

/* Takes the lowest free number again and again, and looks whether it keeps it. */
static void *keeps_opening(void *unused)
{
    while (!is_done) {
        dup2(null, 0);
        for (int i = 0; i < 20; i++)
            if (fcntl(0, F_GETFD) < 0) {
                lost++;
                break;
            }
        close(0);
        int file = open("/dev/null", O_RDONLY);
        char name[32], text[32] = "";
        snprintf(name, sizeof name, "/proc/self/fd/%d", file);
        if (file >= 0 && readlink(name, text, sizeof text - 1) > 0 && strcmp(text, "/dev/null"))
            strange++;
        if (file >= 0 && close(file))
            lost++;
    }
    return unused;
}

int main(void)
{
    null = open("/dev/null", O_RDWR);
    close(0);
    int all_lost = 0, all_strange = 0;
    for (int round = 0; round < 100; round++) {
        pid_t child = fork();
        if (!child) {
            pthread_t other;
            pthread_create(&other, 0, keeps_opening, 0);
            /* Each a request that there is not, and so each a line. */
            for (int i = 0; i < 20; i++)
                syscall(5000 + i);
            is_done = 1;
            pthread_join(other, 0);
            _exit((lost > 0) | (strange > 0) << 1);
        }
        int status;
        waitpid(child, &status, 0);
        all_lost += WEXITSTATUS(status) & 1;
        all_strange += WEXITSTATUS(status) >> 1 & 1;
    }
    NUMBER("programs that lost a file", all_lost);
    NUMBER("programs that saw a file of another", all_strange);
    SHOW(waitpid(-1, 0, WNOHANG));
    return 0;
}
