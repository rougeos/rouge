/* The three signals that the translator needs itself, where the kernel changes what is held back without
   being asked for it by name: in a new program, and during a wait that brings its own set. */
#include "show.h"
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <sys/epoll.h>
#include <sys/select.h>
#include <sys/ucontext.h>
#include <sys/wait.h>

static const int ours[] = { SIGSEGV, SIGBUS, SIGSYS };
static volatile int runs[65];
static void count(int signal) { runs[signal]++; }

static void set(int signal, void *handler, int flags)
{
    struct sigaction action = { .sa_sigaction = handler, .sa_flags = flags };
    sigemptyset(&action.sa_mask);
    sigaction(signal, &action, 0);
}

static void change(int how, int signal)
{
    sigset_t it;
    sigemptyset(&it);
    sigaddset(&it, signal);
    sigprocmask(how, &it, 0);
}

static void show_held(const char *when)
{
    sigset_t now;
    sigprocmask(SIG_BLOCK, 0, &now);
    printf("%s, held: %d %d %d, usr1 %d, usr2 %d\n", when, sigismember(&now, SIGSEGV), sigismember(&now, SIGBUS),
        sigismember(&now, SIGSYS), sigismember(&now, SIGUSR1), sigismember(&now, SIGUSR2));
}

/* --- A new program ------------------------------------------------------------------------------- */

static int again(void)
{
    sigset_t waiting;
    show_held("new program");
    for (int i = 0; i < 3; i++) {
        struct sigaction now;
        sigaction(ours[i], 0, &now);
        sigpending(&waiting);
        printf("%d: ignored %d, pending %d\n", ours[i], now.sa_handler == SIG_IGN, sigismember(&waiting, ours[i]));
        if (now.sa_handler == SIG_IGN)
            SHOW(raise(ours[i]));
    }
    for (int i = 0; i < 3; i++) {
        set(ours[i], count, 0);
        change(SIG_UNBLOCK, ours[i]);
        printf("%d let go: ran %d\n", ours[i], runs[ours[i]]);
    }
    return 0;
}

static void start_again(void)
{
    char *arguments[] = { "masks", "again", 0 };
    fflush(stdout);
    execv("/proc/self/exe", arguments);
}

static void held_over_exec(void)
{
    for (int i = 0; i < 3; i++)
        change(SIG_BLOCK, ours[i]);
    start_again();
}

static void pending_over_exec(void)
{
    change(SIG_BLOCK, SIGBUS);
    raise(SIGBUS);
    start_again();
}

static void ignored_over_exec(void)
{
    for (int i = 0; i < 3; i++)
        set(ours[i], SIG_IGN, 0);
    start_again();
}

static void kept_after_an_exec_that_failed(void)
{
    set(SIGSEGV, SIG_IGN, 0);
    set(SIGBUS, count, 0);
    change(SIG_BLOCK, SIGBUS);
    raise(SIGBUS);
    SHOW(execl("/nothing/there", "x", (char *)0));
    show_held("after");
    SHOW(raise(SIGSEGV));
    change(SIG_UNBLOCK, SIGBUS);
    NUMBER("ran", runs[SIGBUS]);
}

/* --- A wait with its own set --------------------------------------------------------------------- */

enum wait { SUSPEND, OLD_SUSPEND, PPOLL, PSELECT, EPOLL, WAITS };
static const char *const names[] = { "sigsuspend", "old sigsuspend", "ppoll", "pselect", "epoll_pwait" };

/* The kernel's own set has 64 signals. */
static long wait_with(enum wait how, const unsigned long long *mask, int size)
{
    struct { long seconds, nanoseconds; } limit = { 0, 200000000 };
    struct { const void *set; int size; } pair = { mask, size };
    struct epoll_event event;
    switch (how) {
    case SUSPEND: return syscall(SYS_rt_sigsuspend, mask, size);
    case OLD_SUSPEND: return syscall(SYS_sigsuspend, 0, 0, (unsigned)*mask);
    case PPOLL: return syscall(SYS_ppoll, 0, 0, &limit, mask, size);
    case PSELECT: return syscall(SYS_pselect6, 0, 0, 0, 0, &limit, &pair);
    default: return syscall(SYS_epoll_pwait, epoll_create1(0), &event, 1, 200, mask, size);
    }
}

#define BIT(signal) (1ull << ((signal) - 1))
#define THREE (BIT(SIGSEGV) | BIT(SIGBUS) | BIT(SIGSYS))

static void in_wait(int signal, siginfo_t *info, void *context)
{
    sigset_t *before = &((ucontext_t *)context)->uc_sigmask;
    runs[signal]++;
    show_held("in the handler");
    printf("in the frame: %d %d %d, usr1 %d, usr2 %d\n", sigismember(before, SIGSEGV), sigismember(before, SIGBUS),
        sigismember(before, SIGSYS), sigismember(before, SIGUSR1), sigismember(before, SIGUSR2));
    raise(SIGBUS);
    NUMBER("bus inside", runs[SIGBUS]);
}

/* A held signal of the kernel's comes during a wait whose set holds the three. */
static void set_of_the_wait(void)
{
    set(SIGUSR1, in_wait, SA_SIGINFO);
    set(SIGBUS, count, 0);
    change(SIG_BLOCK, SIGUSR1);
    for (enum wait how = 0; how < WAITS; how++) {
        unsigned long long mask = THREE | BIT(SIGUSR2);
        raise(SIGUSR1);
        printf("%s\n", names[how]);
        SHOW(wait_with(how, &mask, 8));
        show_held("after");
        printf("ran %d, bus %d\n", runs[SIGUSR1], runs[SIGBUS]);
    }
}

/* One of the three is held and waits, and the wait's set lets it through. */
static void let_through_by_the_wait(void)
{
    for (int i = 0; i < 3; i++)
        set(ours[i], count, 0);
    for (enum wait how = 0; how < WAITS; how++) {
        int signal = how == OLD_SUSPEND ? SIGSYS : ours[how % 3];
        unsigned long long mask = 0;
        change(SIG_BLOCK, signal);
        raise(signal);
        printf("%s\n", names[how]);
        SHOW(wait_with(how, &mask, 8));
        show_held("after");
        NUMBER("ran", runs[signal]);
        change(SIG_UNBLOCK, signal);
    }
}

static pid_t main_thread;
static void *send_later(void *signal)
{
    usleep(40000);
    syscall(SYS_tgkill, getpid(), main_thread, (int)(long)signal);
    return 0;
}

/* One is sent while a wait holds it back: it runs after. */
static void sent_during_the_wait(void)
{
    main_thread = syscall(SYS_gettid);
    for (int i = 0; i < 3; i++)
        set(ours[i], count, 0);
    for (int i = 0; i < 2; i++) {
        enum wait how = i ? PSELECT : PPOLL;
        unsigned long long mask = THREE;
        pthread_t thread;
        pthread_create(&thread, 0, send_later, (void *)(long)SIGSEGV);
        printf("%s\n", names[how]);
        SHOW(wait_with(how, &mask, 8));
        NUMBER("ran", runs[SIGSEGV]);
        pthread_join(thread, 0);
    }
}

static void wrong_sets(void)
{
    unsigned long long mask = 0;
    for (enum wait how = 0; how < WAITS; how++) {
        if (how == OLD_SUSPEND)
            continue;
        printf("%s\n", names[how]);
        SHOW(wait_with(how, &mask, 4));
        SHOW(wait_with(how, (void *)8, 8));
    }
}

static void one(const char *name, void (*it)(void))
{
    int status;
    printf("== %s\n", name);
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        alarm(10);
        it();
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, &status, 0);
    if (WIFSIGNALED(status))
        printf("ended by %d\n", WTERMSIG(status));
    else if (WEXITSTATUS(status))
        printf("left with %d\n", WEXITSTATUS(status));
}

int main(int count_of, char **arguments)
{
    if (count_of > 1 && !strcmp(arguments[1], "again"))
        return again();
#define ONE(it) one(#it, it)
    ONE(held_over_exec);
    ONE(pending_over_exec);
    ONE(ignored_over_exec);
    ONE(kept_after_an_exec_that_failed);
    ONE(set_of_the_wait);
    ONE(let_through_by_the_wait);
    ONE(sent_during_the_wait);
    ONE(wrong_sets);
    return 0;
}
