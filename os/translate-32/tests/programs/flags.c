/* The processor's flags that a program sets for itself stay as it set them over requests and handlers,
   and none of them reaches the translator's own code. */
#include "show.h"
#include <signal.h>
#include <sys/auxv.h>
#include <sys/ucontext.h>
#include <sys/wait.h>

#define TRAP 0x100u
#define DIRECTION 0x400u
#define NESTED 0x4000u
#define ALIGNMENT 0x40000u
#define ID 0x200000u
#define LOOKED_AT (TRAP | DIRECTION | NESTED | ALIGNMENT | ID)

static void *entry;

/* Sets the flags, makes one request by the old door or by the page's way, and reads the flags again.
   All in one piece, so that no other code of the program runs with them. */
static unsigned across(unsigned set, int by_page)
{
    unsigned after, number = SYS_getpid;
    if (by_page)
        asm volatile("pushfl\n orl %[set], (%%esp)\n popfl\n call *%[entry]\n"
                     " pushfl\n popl %[after]\n pushfl\n andl %[clear], (%%esp)\n popfl"
            : [after] "=&r"(after), "+a"(number)
            : [set] "r"(set), [clear] "i"(~LOOKED_AT), [entry] "m"(entry) : "memory", "cc");
    else
        asm volatile("pushfl\n orl %[set], (%%esp)\n popfl\n int $0x80\n"
                     " pushfl\n popl %[after]\n pushfl\n andl %[clear], (%%esp)\n popfl"
            : [after] "=&r"(after), "+a"(number)
            : [set] "r"(set), [clear] "i"(~LOOKED_AT) : "memory", "cc");
    return after & set;
}

static const struct { const char *name; unsigned flag; } each[] = {
    { "direction", DIRECTION }, { "nested", NESTED }, { "alignment", ALIGNMENT }, { "id", ID },
};

static volatile int traps;
static volatile unsigned seen;

static void on_trap(int signal, siginfo_t *info, void *context)
{
    traps++;
}

static void on_usr(int signal, siginfo_t *info, void *context)
{
    seen = ((ucontext_t *)context)->uc_mcontext.gregs[REG_EFL] & LOOKED_AT;
}

static void one(const char *name, int which, int by_page)
{
    int status;
    printf("== %s, %s\n", name, by_page ? "by the page" : "by the old door");
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        alarm(10);
        if (which < 4) {
            printf("kept: %x\n", across(each[which].flag, by_page));
        } else if (which == 4) {
            struct sigaction action = { .sa_sigaction = on_trap, .sa_flags = SA_SIGINFO };
            sigaction(SIGTRAP, &action, 0);
            across(TRAP, by_page);
            /* How many there are is the page's own matter. */
            HOLDS(traps > 0);
        } else {
            /* A signal that comes with the request: its frame shows the flags of that moment. */
            struct sigaction action = { .sa_sigaction = on_usr, .sa_flags = SA_SIGINFO };
            sigaction(SIGUSR1, &action, 0);
            unsigned number = SYS_tgkill, set = DIRECTION | ALIGNMENT;
            unsigned process = getpid(), thread = syscall(SYS_gettid), after;
            asm volatile("pushfl\n orl %[set], (%%esp)\n popfl\n call *%[entry]\n"
                         " pushfl\n popl %[after]\n pushfl\n andl %[clear], (%%esp)\n popfl"
                : [after] "=&r"(after), "+a"(number)
                : "b"(process), "c"(thread), "d"(SIGUSR1), [set] "r"(set), [clear] "i"(~LOOKED_AT),
                  [entry] "m"(entry) : "memory", "cc");
            printf("in the frame: %x, after: %x\n", seen, after & set);
        }
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, &status, 0);
    if (WIFSIGNALED(status))
        printf("ended by %d\n", WTERMSIG(status));
}

int main(void)
{
    entry = (void *)getauxval(AT_SYSINFO);
    for (int by_page = 0; by_page < 2; by_page++) {
        for (int i = 0; i < 4; i++)
            one(each[i].name, i, by_page);
        one("trap", 4, by_page);
    }
    one("handler", 5, 1);
    return 0;
}
