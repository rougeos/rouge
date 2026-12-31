/* Where signals, segments and the processor's state meet: the places where a translator goes wrong
   quietly. Each case runs in a child of its own, so that one that dies does not hide the others. */
#include "show.h"
#include <asm/ldt.h>
#include <pthread.h>
#include <setjmp.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/ucontext.h>
#include <sys/wait.h>

static volatile int runs[65], depth, deepest;
static void count(int signal) { runs[signal]++; }

static void set(int signal, void *handler, int flags)
{
    struct sigaction action = { .sa_sigaction = handler, .sa_flags = flags };
    sigemptyset(&action.sa_mask);
    sigaction(signal, &action, 0);
}

static void block(int how, int first, int second)
{
    sigset_t it;
    sigemptyset(&it);
    sigaddset(&it, first);
    if (second) sigaddset(&it, second);
    sigprocmask(how, &it, 0);
}

static int held(int signal)
{
    sigset_t now;
    sigprocmask(SIG_BLOCK, 0, &now);
    return sigismember(&now, signal);
}

static int pending(int signal)
{
    sigset_t now;
    sigpending(&now);
    return sigismember(&now, signal);
}

static const int ours[] = { SIGSEGV, SIGBUS, SIGSYS };

/* --- The alternate stack ------------------------------------------------------------------------- */

static void on_deeper(int signal)
{
    if (++depth < 200) raise(signal);
}

static void stack_too_small(void)
{
    /* 8 KB for handlers, and below it 56 KB that are not theirs. */
    char *room = mmap(0, 65536, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    memset(room, 0x5a, 65536);
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        stack_t stack = { .ss_sp = room + 57344, .ss_size = 8192 };
        sigaltstack(&stack, 0);
        set(SIGUSR1, on_deeper, SA_ONSTACK | SA_NODEFER);
        raise(SIGUSR1);
        _exit(0);
    }
    int status, changed = 0;
    waitpid(child, &status, 0);
    for (int i = 0; i < 57344; i++)
        changed += room[i] != 0x5a;
    printf("nested past the end: ended by %d, changed below: %d\n", WIFSIGNALED(status) ? WTERMSIG(status) : 0, changed != 0);
}

static sigjmp_buf back;
static void on_no_frame(int signal, siginfo_t *info, void *context)
{
    printf("instead: signal %d code %d, held before: %d\n", signal, info->si_code,
        sigismember(&((ucontext_t *)context)->uc_sigmask, SIGUSR1));
    siglongjmp(back, 1);
}

static void no_room_for_the_frame(void)
{
    stack_t stack = { .ss_sp = mmap(0, 65536, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0), .ss_size = 65536 };
    sigaltstack(&stack, 0);
    set(SIGUSR1, count, SA_ONSTACK);
    set(SIGSEGV, on_no_frame, SA_SIGINFO);
    if (!sigsetjmp(back, 1))
        raise(SIGUSR1);
    NUMBER("runs", runs[SIGUSR1]);
}

/* --- Signals that the translator needs itself ---------------------------------------------------- */

static void held_back(void)
{
    for (int i = 0; i < 3; i++) {
        int signal = ours[i];
        set(signal, count, 0);
        block(SIG_BLOCK, signal, 0);
        raise(signal);
        raise(signal);
        printf("%d while held: ran %d, pending %d\n", signal, runs[signal], pending(signal));
        block(SIG_UNBLOCK, signal, 0);
        printf("%d after: ran %d, pending %d, held %d\n", signal, runs[signal], pending(signal), held(signal));
        block(SIG_BLOCK, signal, 0);
        raise(signal);
        siginfo_t info;
        sigset_t it;
        sigemptyset(&it);
        sigaddset(&it, signal);
        SHOW(sigwaitinfo(&it, &info));
        block(SIG_UNBLOCK, signal, 0);
        printf("%d taken by waiting: ran %d\n", signal, runs[signal]);
    }
}

static void on_again(int signal)
{
    if (++depth > deepest) deepest = depth;
    if (++runs[signal] < 4) raise(signal);
    depth--;
}

static void not_within_itself(void)
{
    for (int i = 0; i < 3; i++) {
        deepest = 0;
        set(ours[i], on_again, 0);
        raise(ours[i]);
        printf("%d: ran %d, deepest %d\n", ours[i], runs[ours[i]], deepest);
    }
}

static volatile int go, gone;
static pid_t main_thread;
static int sent[2];

static void *sender(void *unused)
{
    while (!go) ;
    syscall(SYS_tgkill, getpid(), main_thread, sent[0]);
    if (sent[1]) syscall(SYS_tgkill, getpid(), main_thread, sent[1]);
    gone = 1;
    return 0;
}

/* Sends while this thread runs its own instructions, with a number in a register for vectors. */
static unsigned send_meanwhile(int signal)
{
    pthread_t thread;
    unsigned value;
    main_thread = syscall(SYS_gettid);
    sent[0] = signal;
    go = gone = 0;
    pthread_create(&thread, 0, sender, 0);
    asm volatile("movd %1, %%xmm3\n movl $1, %2\n 1: pause\n cmpl $0, %3\n je 1b\n"
                 " mov $1000000, %%ecx\n 2: dec %%ecx\n jnz 2b\n movd %%xmm3, %0"
        : "=r"(value) : "r"(0x1234567), "m"(go), "m"(gone) : "ecx", "xmm3", "memory", "cc");
    pthread_join(thread, 0);
    return value;
}

static void sent_from_elsewhere(void)
{
    for (int i = 0; i < 3; i++) {
        int signal = ours[i];
        set(signal, count, 0);
        block(SIG_BLOCK, signal, 0);
        unsigned value = send_meanwhile(signal);
        printf("%d held: ran %d, pending %d, kept %x\n", signal, runs[signal], pending(signal), value);
        block(SIG_UNBLOCK, signal, 0);
        NUMBER("ran", runs[signal]);
    }
}

static void ignored(void)
{
    for (int i = 0; i < 3; i++) {
        set(ours[i], SIG_IGN, 0);
        SHOW(raise(ours[i]));
        printf("%d sent meanwhile: kept %x\n", ours[i], send_meanwhile(ours[i]));
    }
}

/* A fault cannot be held back or ignored: the program ends. */
static void held_fault(void)
{
    set(SIGSEGV, count, 0);
    block(SIG_BLOCK, SIGSEGV, 0);
    *(volatile int *)8 = 1;
}

/* Two different signals, both held, both let go at once: each handler runs, and no mask stays. */
static int order[8], ran;
static void in_order(int signal) { order[ran++ & 7] = signal; }

static void two_at_once(void)
{
    set(SIGUSR1, in_order, 0);
    set(SIGSYS, in_order, 0);
    block(SIG_BLOCK, SIGUSR1, SIGSYS);
    raise(SIGUSR1);
    raise(SIGSYS);
    block(SIG_UNBLOCK, SIGUSR1, SIGSYS);
    printf("ran %d: %d %d, held %d %d\n", ran, order[0], order[1], held(SIGUSR1), held(SIGSYS));
}

/* In a stream. The second is SIGBUS: a SIGSYS sent just as a request is being handed back would take
   that signal's place (README). The stream has an end of its own: where a signal costs more than the pause
   between two, the thread that gets them does nothing else while they come, on the kernel too. */
static void *both(void *unused)
{
    for (int n = 0; n < 20000 && !gone; n++) {
        syscall(SYS_tgkill, getpid(), main_thread, SIGUSR1);
        syscall(SYS_tgkill, getpid(), main_thread, SIGBUS);
        for (volatile int i = 0; i < 2000; i++) ;
    }
    return 0;
}

static void two_in_a_stream(void)
{
    pthread_t thread;
    set(SIGUSR1, count, SA_RESTART);
    set(SIGBUS, count, SA_RESTART);
    main_thread = syscall(SYS_gettid);
    pthread_create(&thread, 0, both, 0);
    for (int i = 0; i < 3000 && !held(SIGUSR1); i++) ;
    gone = 1;
    pthread_join(thread, 0);
    int before = runs[SIGUSR1], other = runs[SIGBUS];
    raise(SIGUSR1);
    raise(SIGBUS);
    printf("still arrive: %d %d, held %d %d\n", runs[SIGUSR1] > before, runs[SIGBUS] > other, held(SIGUSR1), held(SIGBUS));
}

/* One of the three, sent over and over without a pause, by several senders. The kernel holds the next one
   back while a handler runs; a translator that does not can be entered again and again, until its stack for
   signals is over. */
static void *many(void *signal)
{
    for (int i = 0; i < 20000; i++)
        syscall(SYS_tgkill, getpid(), main_thread, (int)(long)signal);
    return 0;
}

static void flood(void)
{
    pthread_t thread[4];
    set(SIGBUS, count, SA_RESTART);
    set(SIGSEGV, count, SA_RESTART);
    main_thread = syscall(SYS_gettid);
    for (int i = 0; i < 4; i++)
        pthread_create(&thread[i], 0, many, (void *)(long)(i < 3 ? SIGBUS : SIGSEGV));
    for (int i = 0; i < 4; i++)
        pthread_join(thread[i], 0);
    printf("arrived: %d %d, held %d %d\n", runs[SIGBUS] > 0, runs[SIGSEGV] > 0, held(SIGBUS), held(SIGSEGV));
}

/* --- Segments ------------------------------------------------------------------------------------- */

static unsigned first_data[4] = { 0x11111111 }, second_data[4] = { 0x22222222 };

static unsigned give(void *base)
{
    struct user_desc it = { .entry_number = -1, .base_addr = (long)base, .limit = 0xfffff,
        .seg_32bit = 1, .limit_in_pages = 1, .useable = 1 };
    if (syscall(SYS_set_thread_area, &it))
        _exit(99);
    return it.entry_number * 8 + 3;
}

static unsigned read_fs(void)
{
    unsigned value;
    asm volatile("mov %%fs, %0" : "=r"(value));
    return value & 0xffff;
}
static void load_fs(unsigned value) { asm volatile("mov %0, %%fs" : : "r"(value)); }
static unsigned through_fs(unsigned at)
{
    unsigned value;
    asm volatile("mov %%fs:(%1), %0" : "=r"(value) : "r"(at));
    return value;
}

static void saved_and_restored(void)
{
    unsigned first = give(first_data), second = give(second_data);
    load_fs(first);
    unsigned saved_first = read_fs();
    load_fs(second);
    unsigned saved_second = read_fs();
    load_fs(saved_first);
    printf("first again: %x\n", through_fs(0));
    load_fs(saved_second);
    printf("second again: %x\n", through_fs(0));
    load_fs(first);
    load_fs(saved_second);
    printf("second after a trap: %x\n", through_fs(0));
    /* The flat segment of the data is a segment too. */
    unsigned flat;
    asm volatile("mov %%ds, %0" : "=r"(flat));
    load_fs(flat);
    printf("flat: %x\n", through_fs((unsigned)second_data));
}

static void on_wrong(int signal, siginfo_t *info, void *context_)
{
    greg_t *r = ((ucontext_t *)context_)->uc_mcontext.gregs;
    printf("signal %d trap %d error %x\n", signal, r[REG_TRAPNO], r[REG_ERR]);
    r[REG_EIP] += 2;
}

static unsigned in_handler;
static int put;
static void on_fs(int signal, siginfo_t *info, void *context_)
{
    greg_t *r = ((ucontext_t *)context_)->uc_mcontext.gregs;
    printf("in the frame: %s\n", r[REG_FS] ? "one" : "none");
    load_fs(in_handler);
    if (put >= 0)
        r[REG_FS] = put;
}

static void selectors_on_return(void)
{
    unsigned first = give(first_data);
    in_handler = first;
    set(SIGUSR1, on_fs, SA_SIGINFO);
    int puts[] = { -1, 0x73, 0x7, 0 };
    for (int i = 0; i < 4; i++) {
        put = puts[i];
        load_fs(0);
        raise(SIGUSR1);
        NUMBER("after, was none", read_fs());
    }
    put = -1;
    load_fs(first);
    raise(SIGUSR1);
    printf("after, was the first: %x\n", through_fs(0));
    set(SIGSEGV, on_wrong, SA_SIGINFO);
    load_fs(0);
    load_fs(0x73);
    NUMBER("an empty one", read_fs());
}

/* Code at the very end of a page, with nothing behind it. */
static unsigned char *at_the_end(const unsigned char *code, int length)
{
    unsigned char *pages = mmap(0, 8192, PROT_READ | PROT_WRITE | PROT_EXEC, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    mprotect(pages + 4096, 4096, PROT_NONE);
    return memcpy(pages + 4096 - length, code, length);
}

static void load_at_the_end(void)
{
    static const unsigned char code[] = { 0x8e, 0xe0, 0xc3 }; /* mov %eax, %fs; ret */
    unsigned first = give(first_data);
    set(SIGSEGV, on_wrong, SA_SIGINFO);
    asm volatile("call *%1" : : "a"(first), "r"(at_the_end(code, sizeof code)) : "memory");
    printf("loaded: %x\n", through_fs(0));
}

static void short_pop(void)
{
    unsigned first = give(first_data), moved;
    load_fs(0);
    asm volatile("mov %%esp, %%esi\n pushw $0x1234\n pushw %%ax\n .byte 0x66, 0x0f, 0xa1\n"
                 " mov %%esi, %0\n sub %%esp, %0\n mov %%esi, %%esp"
        : "=c"(moved) : "a"(first) : "esi", "memory");
    printf("stack moved by %u, holds %x\n", moved, through_fs(0));
}

/* --- The state of the units for sums --------------------------------------------------------------- */

static unsigned word_at(const unsigned char *at)
{
    unsigned value;
    memcpy(&value, at, 4);
    return value;
}

static int what;
static void on_state(int signal, siginfo_t *info, void *context_)
{
    ucontext_t *context = context_;
    unsigned char *old = (void *)context->uc_mcontext.fpregs, *later = old + 112;
    if (signal == SIGILL)
        context->uc_mcontext.gregs[REG_EIP] += 2;
    unsigned size = word_at(later + 464 + 16), whole = word_at(later + 464 + 4);
    if (what == 0) {
        printf("old: cw %x sw %x tag %x cs %x ds %x status %x\n", word_at(old), word_at(old + 4) & 0xffff3fff,
            word_at(old + 8), word_at(old + 16), word_at(old + 24), word_at(old + 108) >> 16);
        printf("marks %x, whole less size %u, end %x, header has both first %d\n", word_at(later + 464), whole - size,
            word_at(later + size), (word_at(later + 512) & 3) == 3);
    }
    if (what <= 1) {
        /* The control word rounds to zero, and the top register is 2. */
        static const unsigned char two[10] = { 0, 0, 0, 0, 0, 0, 0, 0x80, 0x00, 0x40 };
        old[0] = 0x7f, old[1] = 0x0f;
        memcpy(old + 28, two, 10);
    }
    if (what == 1) /* Without its end it is no long state: only the first part counts. */
        memset(later + size, 0, 4);
    if (what == 2) /* A header that no processor wrote. */
        later[512 + 16] = 1;
    if (what == 3) /* Bits of the vectors' control word that there are not. */
        later[24 + 3] = 0xff;
}

static void legacy_state(void)
{
    set(SIGILL, on_state, SA_SIGINFO);
    set(SIGUSR1, on_state, SA_SIGINFO);
    for (what = 0; what < 2; what++) {
        for (int by_request = 0; by_request < 2; by_request++) {
            unsigned short control;
            double top;
            if (by_request)
                asm volatile("fninit\n fld1\n int $0x80\n fnstcw %0\n fstpl %1" : "=m"(control), "=m"(top)
                    : "a"(SYS_tgkill), "b"(getpid()), "c"((int)syscall(SYS_gettid)), "d"(SIGUSR1) : "memory");
            else
                asm volatile("fninit\n fld1\n ud2\n fnstcw %0\n fstpl %1" : "=m"(control), "=m"(top) : : "memory");
            printf("case %d way %d: control %x top %g\n", what, by_request, control, top);
        }
    }
}

static void bad_state(int which)
{
    what = which;
    set(SIGILL, on_state, SA_SIGINFO);
    asm volatile("ud2");
    printf("went on\n");
}
static void bad_header(void) { bad_state(2); }
static void bad_control(void) { bad_state(3); }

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

int main(void)
{
#define ONE(it) one(#it, it)
    ONE(stack_too_small);
    ONE(no_room_for_the_frame);
    ONE(held_back);
    ONE(not_within_itself);
    ONE(sent_from_elsewhere);
    ONE(ignored);
    ONE(held_fault);
    ONE(two_at_once);
    ONE(two_in_a_stream);
    ONE(flood);
    ONE(saved_and_restored);
    ONE(selectors_on_return);
    ONE(load_at_the_end);
    ONE(short_pop);
    ONE(legacy_state);
    ONE(bad_header);
    ONE(bad_control);
    return 0;
}
