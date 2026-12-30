/* Waiting for files, for time and for words in memory. */
#include "show.h"
#include <fcntl.h>
#include <linux/futex.h>
#include <poll.h>
#include <signal.h>
#include <sys/epoll.h>
#include <sys/eventfd.h>
#include <sys/inotify.h>
#include <sys/mman.h>
#include <sys/resource.h>
#include <sys/select.h>
#include <sys/signalfd.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/wait.h>
#include <time.h>

static int ready[2], empty[2];
static void on_signal(int signal) { }

static void sets(void)
{
    /* Room for 32 files each, and a word behind that must stay as it is. */
    unsigned read_[2] = { 1u << ready[0] | 1u << empty[0], 0xdeadbeef }, write_[2] = { 1u << ready[1], 0xcafecafe };
    struct timeval wait = { 0, 10000 };
    SHOW(syscall(SYS__newselect, 32, read_, write_, 0, &wait));
    printf("%x %x %x %x\n", read_[0] == 1u << ready[0], write_[0] == 1u << ready[1], read_[1], write_[1]);
    HOLDS(wait.tv_usec > 0);
    read_[0] = 1u << empty[0];
    wait = (struct timeval){ 0, 3000 };
    SHOW(select(empty[0] + 1, (fd_set *)read_, 0, 0, &wait));
    printf("%x %ld\n", read_[0], (long)wait.tv_usec);
    unsigned long values[5] = { 32, 0, (long)write_, 0, 0 };
    SHOW(syscall(SYS_select, values));
    struct { const void *set; size_t size; } mask = { 0, 8 };
    struct timespec finer = { 0, 3000000 };
    read_[0] = 1u << empty[0];
    SHOW(syscall(SYS_pselect6, 32, read_, 0, 0, &finer, &mask));
    NUMBER("left", finer.tv_nsec);
    struct { long long seconds, nanoseconds; } later = { 0, 3000000 };
    read_[0] = 1u << ready[0];
    SHOW(syscall(413, 32, read_, 0, 0, &later, 0));
    HOLDS(later.nanoseconds > 0);
    SHOW(select(-1, 0, 0, 0, &wait));
    read_[0] = 1u << 31;
    SHOW(select(32, (fd_set *)read_, 0, 0, 0));
    SHOW(select(32, (void *)8, 0, 0, 0));
    wait = (struct timeval){ 0, 1000 };
    SHOW(select(0, 0, 0, 0, &wait));

    /* More files than the usual set holds. */
    struct rlimit limit = { 3000, 3000 };
    static unsigned many[100];
    if (!setrlimit(RLIMIT_NOFILE, &limit) && dup2(ready[0], 2500) == 2500) {
        many[2500 / 32] = 1u << 2500 % 32;
        SHOW(syscall(SYS__newselect, 2501, many, 0, 0, 0));
        HOLDS(many[2500 / 32] == 1u << 2500 % 32);
        close(2500);
    }
}

static void lists(void)
{
    struct pollfd files[2] = { { ready[0], POLLIN }, { empty[0], POLLIN } };
    struct timespec wait = { 0, 2000000 };
    sigset_t open;
    SHOW(poll(files, 2, 1000));
    printf("%x %x\n", files[0].revents, files[1].revents);
    SHOW(poll(files + 1, 1, 2));
    SHOW(ppoll(files + 1, 1, &wait, 0));
    /* A signal that is let in only while waiting. */
    sigset_t held;
    struct sigaction action = { .sa_handler = on_signal };
    sigaction(SIGUSR1, &action, 0);
    sigemptyset(&held);
    sigemptyset(&open);
    sigaddset(&held, SIGUSR1);
    sigprocmask(SIG_BLOCK, &held, 0);
    raise(SIGUSR1);
    SHOW(ppoll(files + 1, 1, 0, &open));
    raise(SIGUSR1);
    SHOW(pselect(empty[0] + 1, 0, 0, 0, 0, &open));

    int events = epoll_create1(EPOLL_CLOEXEC);
    struct epoll_event event = { EPOLLIN, { .u64 = 0x1122334455667788 } }, got[4];
    SHOW(epoll_ctl(events, EPOLL_CTL_ADD, ready[0], &event));
    SHOW(epoll_ctl(events, EPOLL_CTL_ADD, ready[0], &event));
    SHOW(epoll_wait(events, got, 4, 1000));
    HOLDS(got[0].data.u64 == 0x1122334455667788);
    SHOW(epoll_pwait(events, got, 4, 0, &open));
    SHOW(epoll_ctl(events, EPOLL_CTL_DEL, ready[0], 0));
    raise(SIGUSR1);
    SHOW(epoll_pwait(events, got, 4, -1, &open));
    struct { long long seconds, nanoseconds; } later = { 0, 1000000 };
    SHOW(syscall(441, events, got, 4, &later, 0, 0));
    SHOW(epoll_wait(events, got, 0, 0));
    close(events);

    int signals = signalfd(-1, &held, SFD_CLOEXEC);
    struct signalfd_siginfo info;
    raise(SIGUSR1);
    SHOW(read(signals, &info, sizeof info));
    NUMBER("signal", info.ssi_signo);
    close(signals);
    sigprocmask(SIG_SETMASK, &open, 0);
}

static void words(void)
{
    static int word = 5, other = 1;
    struct timespec wait = { 0, 2000000 }, end;
    SHOW(syscall(SYS_futex, &word, FUTEX_WAIT, 4, 0, 0, 0));
    SHOW(syscall(SYS_futex, &word, FUTEX_WAIT_PRIVATE, 5, &wait, 0, 0));
    clock_gettime(CLOCK_MONOTONIC, &end);
    SHOW(syscall(SYS_futex, &word, FUTEX_WAIT_BITSET, 5, &end, 0, 1));
    struct { long long seconds, nanoseconds; } later = { 0, 2000000 };
    SHOW(syscall(422, &word, FUTEX_WAIT, 5, &later, 0, 0));
    /* The upper half of these is a gap, and may hold anything. */
    later.nanoseconds |= 0x7700000000000000;
    SHOW(syscall(422, &word, FUTEX_WAIT, 5, &later, 0, 0));
    wait.tv_nsec = 1000000000;
    SHOW(syscall(SYS_futex, &word, FUTEX_WAIT, 5, &wait, 0, 0));
    SHOW(syscall(SYS_futex, &word, FUTEX_WAKE, 1, 0, 0, 0));
    SHOW(syscall(SYS_futex, &word, FUTEX_CMP_REQUEUE, 1, 1, &other, 4));
    SHOW(syscall(SYS_futex, &word, FUTEX_WAKE_OP, 1, 1, &other, FUTEX_OP(FUTEX_OP_ADD, 6, FUTEX_OP_CMP_EQ, 1)));
    NUMBER("other", other);
    SHOW(syscall(SYS_futex, 8, FUTEX_WAIT, 4, 0, 0, 0));
    SHOW(syscall(SYS_futex, &word, 77, 4, 0, 0, 0));
    struct { unsigned long long value, address; unsigned flags, gap; } several[2] = { { 5, (long)&word, 2, 0 }, { 7, (long)&other, 2, 0 } };
    struct { long long seconds, nanoseconds; } now = { end.tv_sec, end.tv_nsec };
    SHOW(syscall(449, several, 2, 0, &now, CLOCK_MONOTONIC));
    several[1].value = 8;
    SHOW(syscall(449, several, 2, 0, &now, CLOCK_MONOTONIC));

    int *shared = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    fflush(stdout);
    if (!fork()) {
        usleep(20000);
        *shared = 1;
        syscall(SYS_futex, shared, FUTEX_WAKE, 1, 0, 0, 0);
        _exit(0);
    }
    while (!*shared)
        syscall(SYS_futex, shared, FUTEX_WAIT, 0, 0, 0, 0);
    NUMBER("woken", *shared);
    wait4(-1, 0, 0, 0);
}

static void counters(void)
{
    unsigned long long number = 0;
    int counter = eventfd(3, EFD_NONBLOCK);
    eventfd_write(counter, 0x100000000ULL);
    SHOW(read(counter, &number, 8));
    printf("%llx\n", number);
    SHOW(read(counter, &number, 8));
    close(counter);

    int watch = inotify_init1(IN_NONBLOCK);
    char events[200];
    /* A sandbox keeps what an earlier run left. */
    unlink("watched/new");
    mkdir("watched", 0700);
    WORKS(inotify_add_watch(watch, "watched", IN_CREATE));
    close(open("watched/new", O_CREAT, 0600));
    SHOW(read(watch, events, sizeof events));
    printf("%x %s\n", ((struct inotify_event *)events)->mask, ((struct inotify_event *)events)->name);
    close(watch);
}

/* A number of files far above what the table of them holds, with sets that end where the memory does. */
static void more_than_there_are(void)
{
    /* A table of files is as large as the highest file needed when it was made: a copy of a copy that has
       only low ones is the smallest there is. */
    fflush(stdout);
    for (int copy = 0; copy < 2; copy++) {
        pid_t child = fork();
        if (child) {
            waitpid(child, 0, 0);
            if (copy)
                _exit(0);
            return;
        }
        syscall(SYS_close_range, 16, ~0u, 0);
    }
    char *pages = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    mprotect(pages + 4096, 4096, PROT_NONE);
    unsigned *set = (unsigned *)(pages + 4096) - 32;
    struct timeval now = { 0, 0 };
    struct timespec no_time = { 0, 0 };
    set[0] = 1u << ready[0], set[31] = 0x55;
    SHOW(syscall(SYS__newselect, 100000, set, 0, 0, &now));
    NUMBER("found", set[0]);
    NUMBER("untouched", set[31]);
    SHOW(syscall(SYS_pselect6, 100000, set, 0, 0, &no_time, 0));
    SHOW(syscall(SYS__newselect, 2000000, 0, 0, 0, &now));
    SHOW(syscall(SYS__newselect, -1, 0, 0, 0, &now));
    /* The table is small here, and the sets hold as much as it does. */
    unsigned *two = (unsigned *)(pages + 4096) - 2;
    two[0] = 1u << ready[0], two[1] = 0;
    SHOW(syscall(SYS__newselect, 1024, two, 0, 0, &now));
    NUMBER("found", two[0]);
    /* Of an operation that there is not, the rest is not looked at. */
    unsigned word = 0;
    SHOW(syscall(SYS_futex, &word, 0x200, 0, (void *)1, 0, 0));
    fflush(stdout);
    _exit(0);
}

int main(void)
{
    pipe(ready);
    pipe(empty);
    write(ready[1], "x", 1);
    sets();
    lists();
    words();
    counters();
    more_than_there_are();
    return 0;
}
