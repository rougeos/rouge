/* Signals: when a handler runs, what it is told, and what it may change. */
#include "show.h"
#include <fenv.h>
#include <math.h>
#include <setjmp.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <sys/ucontext.h>
#include <sys/wait.h>
#include <time.h>

static volatile int count, last, depth, deepest;

static void on_signal(int signal)
{
    count++;
    last = signal;
}

static void set(int signal, void *handler, int flags)
{
    struct sigaction action = { .sa_sigaction = handler, .sa_flags = flags };
    sigemptyset(&action.sa_mask);
    sigaction(signal, &action, 0);
}

static void setting(void)
{
    struct sigaction old;
    set(SIGUSR1, on_signal, SA_RESTART);
    SHOW(sigaction(SIGUSR1, 0, &old));
    HOLDS(old.sa_handler == on_signal);
    printf("flags %x\n", old.sa_flags & ~0x04000000);
    SHOW(raise(SIGUSR1));
    NUMBER("count", count);
    SHOW(sigaction(SIGKILL, &old, 0));
    SHOW(sigaction(65, 0, &old));
    SHOW(sigaction(SIGKILL, 0, &old));
    HOLDS(signal(SIGUSR2, SIG_IGN) == SIG_DFL);
    HOLDS(signal(SIGUSR2, SIG_DFL) == SIG_IGN);
    HOLDS(syscall(SYS_signal, SIGUSR2, on_signal) == (long)SIG_DFL);
    raise(SIGUSR2);
    NUMBER("count", count);
    HOLDS(signal(SIGUSR2, SIG_DFL) == SIG_DFL);
    set(SIGUSR2, on_signal, SA_RESETHAND);
    raise(SIGUSR2);
    sigaction(SIGUSR2, 0, &old);
    HOLDS(old.sa_handler == SIG_DFL);
}

static void holding_back(void)
{
    sigset_t set_, old, waiting;
    unsigned first;
    count = 0;
    sigemptyset(&set_);
    sigaddset(&set_, SIGUSR1);
    sigaddset(&set_, SIGSEGV);
    SHOW(sigprocmask(SIG_BLOCK, &set_, &old));
    raise(SIGUSR1);
    raise(SIGUSR1);
    NUMBER("count", count);
    SHOW(sigpending(&waiting));
    printf("%d %d\n", sigismember(&waiting, SIGUSR1), sigismember(&waiting, SIGUSR2));
    SHOW(syscall(SYS_sigpending, &first));
    printf("%x\n", first);
    sigprocmask(SIG_BLOCK, 0, &set_);
    printf("held: %d %d %d\n", sigismember(&set_, SIGUSR1), sigismember(&set_, SIGSEGV), sigismember(&set_, SIGSYS));
    SHOW(syscall(SYS_sgetmask));
    SHOW(sigprocmask(SIG_SETMASK, &old, 0));
    NUMBER("count", count);
    SHOW(sigprocmask(77, &old, 0));
    first = 1 << (SIGUSR1 - 1);
    unsigned before;
    SHOW(syscall(SYS_sigprocmask, SIG_SETMASK, &first, &before));
    printf("%x\n", before);
    raise(SIGUSR1);
    NUMBER("count", count);
    SHOW(syscall(SYS_ssetmask, 0));
    NUMBER("count", count);

    sigemptyset(&set_);
    sigaddset(&set_, SIGUSR1);
    sigprocmask(SIG_BLOCK, &set_, &old);
    raise(SIGUSR1);
    SHOW(sigsuspend(&old));
    NUMBER("count", count);
    raise(SIGUSR1);
    SHOW(syscall(SYS_sigsuspend, 0, 0, 0));
    NUMBER("count", count);
    sigprocmask(SIG_BLOCK, 0, &set_);
    printf("held again: %d\n", sigismember(&set_, SIGUSR1));

    siginfo_t info;
    struct timespec soon = { 0, 1000000 };
    union sigval value = { .sival_int = 1234567 };
    SHOW(sigqueue(getpid(), SIGUSR1, value));
    SHOW(sigwaitinfo(&set_, &info));
    printf("%d %d %d %d\n", info.si_signo, info.si_code, info.si_value.sival_int, info.si_pid == getpid());
    SHOW(sigtimedwait(&set_, &info, &soon));
    sigprocmask(SIG_SETMASK, &old, 0);
}

static void on_info(int signal, siginfo_t *info, void *context)
{
    printf("signal %d: code %d errno %d", signal, info->si_code, info->si_errno);
    if (info->si_code == SI_QUEUE)
        printf(" value %d", info->si_value.sival_int);
    if (signal == SIGCHLD)
        printf(" status %d child %d", info->si_status, info->si_pid != 0);
    printf("\n");
}

static void what_is_told(void)
{
    union sigval value = { .sival_int = -5 };
    set(SIGRTMIN + 3, on_info, SA_SIGINFO);
    set(SIGCHLD, on_info, SA_SIGINFO);
    sigqueue(getpid(), SIGRTMIN + 3, value);
    raise(SIGRTMIN + 3);
    kill(getpid(), SIGRTMIN + 3);
    fflush(stdout);
    if (!fork())
        _exit(9);
    while (wait(0) > 0 || errno == EINTR) ;
    set(SIGCHLD, SIG_DFL, 0);
}

static void on_nested(int signal)
{
    depth++;
    if (depth > deepest) deepest = depth;
    if (++count < 5) raise(signal);
    depth--;
}

static void nesting(void)
{
    count = 0;
    set(SIGUSR1, on_nested, SA_NODEFER);
    raise(SIGUSR1);
    NUMBER("deepest", deepest);
    deepest = count = 0;
    set(SIGUSR1, on_nested, 0);
    raise(SIGUSR1);
    NUMBER("deepest without", deepest);
}

static void on_registers(int signal, siginfo_t *info, void *context_)
{
    ucontext_t *context = context_;
    greg_t *r = context->uc_mcontext.gregs;
    printf("signal %d code %d trap %d error %d: eax %x ebx %x ecx %x edx %x esi %x edi %x ebp %x cs %x\n", signal, info->si_code,
        r[REG_TRAPNO], r[REG_ERR], r[REG_EAX], r[REG_EBX], r[REG_ECX], r[REG_EDX], r[REG_ESI], r[REG_EDI], r[REG_EBP], r[REG_CS]);
    HOLDS(info->si_addr == (void *)r[REG_EIP]);
    r[REG_EAX] = 0xa1;
    r[REG_EBX] = 0xb1;
    r[REG_EDI] = 0xd1;
    r[REG_EIP] += 2;
}

static void registers(void)
{
    unsigned a, b, D, flags;
    set(SIGILL, on_registers, SA_SIGINFO);
    asm volatile("push %%ebp\n mov $0x66, %%ebp\n stc\n ud2\n pushf\n pop %%edx\n pop %%ebp" : "=a"(a), "=b"(b), "=D"(D), "=d"(flags)
        : "a"(0x11), "b"(0x22), "c"(0x33), "d"(0x44), "S"(0x55), "D"(0x77) : "cc", "memory");
    printf("after: %x %x %x carry %u\n", a, b, D, flags & 1);
}

static void on_fault(int signal, siginfo_t *info, void *context_)
{
    ucontext_t *context = context_;
    greg_t *r = context->uc_mcontext.gregs;
    printf("signal %d code %d trap %d", signal, info->si_code, r[REG_TRAPNO]);
    if (signal == SIGFPE) r[REG_ECX] = 1;
    if (signal == SIGSEGV) printf(" address %lx", (long)info->si_addr), r[REG_EAX] = (long)&count;
    printf("\n");
}

static void faults(void)
{
    set(SIGFPE, on_fault, SA_SIGINFO);
    set(SIGSEGV, on_fault, SA_SIGINFO);
    set(SIGTRAP, on_fault, SA_SIGINFO);
    int a = 7, c = 0;
    asm volatile("cltd\n idivl %%ecx" : "+a"(a), "+c"(c) : : "edx", "cc");
    printf("%d\n", a);
    asm volatile("movl $5, (%%eax)" : : "a"(0x123) : "memory");
    NUMBER("count", count);
    asm volatile("int3");
}

static sigjmp_buf back;
static void on_jump(int signal) { siglongjmp(back, 3); }

static void on_other_stack(int signal)
{
    stack_t now;
    int here;
    sigaltstack(0, &now);
    printf("on it: %d, flags %x, too few: ", (char *)&here >= (char *)now.ss_sp && (char *)&here < (char *)now.ss_sp + now.ss_size, now.ss_flags);
    SHOW(sigaltstack(&now, 0));
}

static __attribute__((noinline)) int deep(int n)
{
    volatile char room[4096];
    room[0] = n;
    return n ? deep(n + 1) + room[0] : 0;
}

static void stacks(void)
{
    static char room[65536];
    stack_t stack = { .ss_sp = room, .ss_size = sizeof room }, old, small = { .ss_sp = room, .ss_size = 100 };
    SHOW(sigaltstack(&small, 0));
    SHOW(sigaltstack(&stack, &old));
    printf("before: flags %x\n", old.ss_flags);
    set(SIGUSR1, on_other_stack, SA_ONSTACK);
    raise(SIGUSR1);
    /* A stack that is full can only be told of on another. */
    set(SIGSEGV, on_jump, SA_ONSTACK);
    int came = sigsetjmp(back, 1);
    if (!came)
        deep(1);
    NUMBER("came back from a full stack", came);
    stack.ss_flags = SS_DISABLE;
    SHOW(sigaltstack(&stack, &old));
    HOLDS(old.ss_sp == room && old.ss_size == sizeof room);
}

static void on_sums(int signal)
{
    count++;
    volatile double x = 3;
    for (int i = 0; i < 20; i++)
        x = sqrt(x) * 1.7;
    asm volatile("pcmpeqb %%xmm0, %%xmm0\n pcmpeqb %%xmm7, %%xmm7" : : : "xmm0", "xmm7");
    asm volatile("fninit\n fldpi\n fldpi\n fldpi");
}

/* A handler that calculates must not disturb who it broke into. */
static void sums(void)
{
    struct itimerval often = { { 0, 1000 }, { 0, 1000 } }, never = { 0 };
    /* Both rounded to the size they have in memory: a compiler may keep one of them in a longer register. */
    volatile double expected, came;
    double sum = 0, again;
    count = 0;
    set(SIGALRM, on_sums, SA_RESTART);
    for (int i = 1; i < 10000; i++)
        sum += sin(i) / i;
    expected = sum;
    setitimer(ITIMER_REAL, &often, 0);
    int wrong = 0;
    while (count < 30) {
        again = 0;
        for (int i = 1; i < 10000; i++)
            again += sin(i) / i;
        came = again;
        wrong += came != expected;
    }
    setitimer(ITIMER_REAL, &never, 0);
    NUMBER("wrong sums", wrong);
    fesetround(FE_UPWARD);
    raise(SIGALRM);
    HOLDS(fegetround() == FE_UPWARD);
    fesetround(FE_TONEAREST);
}

/* Requests that a signal breaks off, with and without starting again. */
static void breaking_off(void)
{
    int pipes[2];
    char byte;
    struct itimerval soon = { { 0, 0 }, { 0, 20000 } };
    struct timespec second = { 1, 0 }, left = { 9, 9 };
    pipe(pipes);
    set(SIGALRM, on_signal, 0);
    setitimer(ITIMER_REAL, &soon, 0);
    SHOW(read(pipes[0], &byte, 1));
    setitimer(ITIMER_REAL, &soon, 0);
    SHOW(nanosleep(&second, &left));
    HOLDS(left.tv_sec == 0 && left.tv_nsec > 0);
    set(SIGALRM, on_signal, SA_RESTART);
    if (!fork()) {
        usleep(100000);
        write(pipes[1], "x", 1);
        _exit(0);
    }
    count = 0;
    setitimer(ITIMER_REAL, &soon, 0);
    SHOW(read(pipes[0], &byte, 1));
    NUMBER("count", count);
    wait(0);
    setitimer(ITIMER_REAL, &soon, 0);
    SHOW(pause());
}

static void on_leave(int signal, siginfo_t *info, void *context_)
{
    ucontext_t *context = context_;
    printf("held on return: %d\n", sigismember(&context->uc_sigmask, SIGUSR2));
    sigaddset(&context->uc_sigmask, SIGUSR2);
}

static void changing_the_mask(void)
{
    sigset_t now;
    set(SIGUSR1, on_leave, SA_SIGINFO);
    raise(SIGUSR1);
    sigprocmask(SIG_BLOCK, 0, &now);
    HOLDS(sigismember(&now, SIGUSR2));
    sigemptyset(&now);
    sigprocmask(SIG_SETMASK, &now, 0);
}

/* How a program ends that a signal ends. */
static void ending(int signal, const char *how)
{
    int status;
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        struct sigaction none = { .sa_handler = SIG_DFL };
        sigaction(signal, &none, 0);
        if (*how == 'r') raise(signal);
        if (*how == 'f') asm volatile("mov %0, %%eax\n mov (%%eax), %%eax" : : "r"(8) : "eax");
        if (*how == 'h') { sigset_t all; sigfillset(&all); sigprocmask(SIG_SETMASK, &all, 0); *(volatile int *)8 = 1; }
        if (*how == 'i') { none.sa_handler = SIG_IGN; sigaction(signal, &none, 0); *(volatile int *)8 = 1; }
        _exit(0);
    }
    waitpid(child, &status, 0);
    printf("%s %d: ended by %d\n", how, signal, WIFSIGNALED(status) ? WTERMSIG(status) : 0);
}

int main(void)
{
    setting();
    holding_back();
    what_is_told();
    nesting();
    registers();
    faults();
    stacks();
    sums();
    breaking_off();
    changing_the_mask();
    ending(SIGTERM, "raised");
    ending(SIGSEGV, "fault");
    ending(SIGSEGV, "held fault");
    ending(SIGSEGV, "ignored fault");
    ending(SIGABRT, "raised");
    ending(SIGCHLD, "raised");
    ending(SIGSYS, "raised");
    ending(SIGRTMIN, "raised");
    return 0;
}
