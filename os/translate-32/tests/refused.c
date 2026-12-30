/* What the translator does not translate: the errors, and the lines that the journal gets. It is the
   journal itself, so it runs where /run is its own (refused.sh). */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <linux/aio_abi.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <sys/un.h>
#include <unistd.h>

static int journal;

/* Each line that came: its last part, after the first one whole. */
static int lines(int is_shown)
{
    static int count;
    char line[600];
    ssize_t length;
    for (; (length = recv(journal, line, sizeof line - 1, MSG_DONTWAIT)) >= 0; count++) {
        line[length] = 0;
        if (is_shown)
            printf("  %s", count ? strstr(line, "MESSAGE=") : line);
    }
    return count;
}

static void ask(const char *what, long answer)
{
    printf("%s: %ld %s\n", what, answer, answer < 0 ? strerrorname_np(errno) : "");
    lines(1);
}

int main(void)
{
    struct sockaddr_un address = { AF_UNIX, "/run/systemd/journal/socket" };
    mkdir("/run/systemd", 0755);
    mkdir("/run/systemd/journal", 0755);
    journal = socket(AF_UNIX, SOCK_DGRAM, 0);
    if (bind(journal, (void *)&address, sizeof address))
        return perror("bind"), 1;

    aio_context_t context = 0;
    ask("io_setup", syscall(SYS_io_setup, 5, &context));
    ask("io_setup, again", syscall(SYS_io_setup, 5, &context));
    ask("ptrace", syscall(SYS_ptrace, 0, 0, 0, 0));
    ask("io_uring_setup", syscall(SYS_io_uring_setup, 5, 0));
    ask("clone3, which every C library tries first", syscall(SYS_clone3, 0, 0));
    ask("rseq, as well", syscall(SYS_rseq, 0, 0, 0, 0));
    ask("a number that there is not", syscall(5000));
    ask("the largest number", syscall(-1));

    int null = open("/dev/null", O_RDWR), file = open("/proc/self/exe", O_RDONLY);
    ask("a device request", ioctl(null, _IOWR('V', 1, long[7]), 0));
    ask("the same of a file, which is no device", ioctl(file, _IOWR('V', 2, long[7]), 0));
    ask("of no file", ioctl(-1, _IOWR('V', 3, long[7]), 0));
    int internet = socket(AF_INET, SOCK_DGRAM, 0);
    ask("a table of the packet filter", setsockopt(internet, 0, 64, &file, 4));

    for (int i = 0; i < 40; i++) {
        syscall(6000 + i);
        lines(0);
    }
    printf("after forty more: %d lines\n", lines(0));
    return 0;
}
