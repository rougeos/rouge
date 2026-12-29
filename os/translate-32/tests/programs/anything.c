/* Most requests with values that make no sense, and some that do: the errors must be the same, and
   nothing may break. What is left out is in the first list below, with its reason; of those in the second
   only that they fail is compared. What one number answers is one line; `anything NUMBER` shows each call. */
#include "show.h"
#include <fcntl.h>
#include <sched.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/wait.h>

enum { ROUNDS = 150, LAST = 473 };

/* Left out, each for its reason. */
static const short left_out[] = {
    /* they end or start something, or wait for ever */
    1, 2, 11, 17, 29, 31, 32, 35, 37, 72, 119, 120, 173, 179, 190, 238, 252, 270, 358, 435, 129, 178, 335, 424, 142, 82, 308, 413,
    /* they answer an address, or change this program's memory under its feet */
    45, 90, 91, 125, 144, 163, 192, 219, 257, 258, 311, 397, 398, 243, 123, 380, 384, 453, 462, 172, 186, 67, 48, 174, 136,
    /* they change the whole computer, or would with a value that is right */
    36, 88, 111, 21, 22, 52, 61, 74, 87, 115, 121, 128, 217, 310, 346, 350, 25, 79, 124, 264, 343, 404, 405, 103, 51, 131, 27, 101, 110, 344,
    40, 38, 10, 39, 83, 9, 14, 301, 302, 303, 304, 353, 432, 442, 429, 428, 467, 357, 336, 97, 34, 289, 160, 159,
    /* the translator does not have them (src/requests/rows.rs), or they see that it is there */
    18, 26, 28, 59, 62, 84, 86, 89, 109, 113, 134, 149, 166, 245, 246, 247, 248, 249, 274, 275, 276, 283, 286, 287, 288, 294,
    317, 354, 374, 385, 386, 416, 425, 426, 427, 450, 471, 349, 312,
    /* their answers change from run to run */
    13, 43, 78, 116, 20, 64, 65, 66, 224, 132, 147, 57, 77, 7, 114, 284, 355, 334 /* writes at random */, 265, 403, 41, 63, 330,
};

/* When several things are wrong at once, the translator finds another of them first: it reads what lies in
   memory before it asks the kernel. Only that they fail is compared. */
static const short other_order[] = {
    55, 81, 145, 146, 177, 221, 240, 241, 244, 259, 267, 277, 281, 316, 325, 333, 337, 345, 347, 348, 370, 372, 378, 379,
    394, 396, 400, 401, 407, 411, 417, 421, 422, 440, 449, 455,
};

static unsigned seed;
static unsigned chance(unsigned below)
{
    seed = seed * 1103515245 + 12345;
    return (seed >> 8) % below;
}

static char *memory;
static int *answers;
static int file;

/* Fills the memory with small numbers, so that a time in it is short and an address in it is none. */
static void fill(void)
{
    for (int i = 0; i < 1024; i++)
        ((unsigned *)memory)[i] = chance(3) ? chance(4) : chance(2) ? 0xffffffff : chance(5000);
}

static long value(void)
{
    static const unsigned odd[] = { 0, 1, 2, 3, 4, 8, 16, 12, 24, 4096, 0x7fffffff, 0x80000000, 0xffffffff, 0xfffffffe, 0xffff, 0x10000, 100, 88 };
    switch (chance(6)) {
    case 0: return chance(5);
    case 1: return odd[chance(sizeof odd / sizeof *odd)];
    case 2: return (long)memory + 4 * chance(200);
    case 3: return (long)memory + 4096 - chance(64);
    case 4: return file;
    default: return chance(2) ? 8 : 0xfffff000 - chance(5000);
    }
}

static int is_in(int number, const short *list, int count)
{
    while (count--)
        if (list[count] == number)
            return 1;
    return 0;
}
#define IS_IN(number, list) is_in(number, list, sizeof(list) / sizeof *(list))

int main(int count, char **arguments)
{
    int only = count > 1 ? atoi(arguments[1]) : 0;
    /* At one place, for its address is also given where a number is asked for. */
    memory = mmap((void *)0x50000000, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0);
    answers = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    mprotect(memory + 4096, 4096, PROT_NONE);
    for (int number = 0; number < LAST; number++) {
        if (only ? number != only : IS_IN(number, left_out))
            continue;
        memset(answers, 0, 4096);
        pid_t child = fork();
        if (!child) {
            /* Which process numbers there are differs from run to run, and several requests answer by it: so
               they are made where this is the only process. Nothing that it has open is anyone else's, nor are
               its queues and their keys. */
            unshare(CLONE_NEWIPC | CLONE_NEWPID) < 0 ? unshare(CLONE_NEWUSER | CLONE_NEWIPC | CLONE_NEWPID) : 0;
            pid_t alone = fork();
            if (alone) {
                int status = 0;
                waitpid(alone, &status, 0);
                answers[ROUNDS] = status;
                _exit(0);
            }
            prctl(PR_SET_PDEATHSIG, SIGKILL);
            struct rlimit limit = { 60, 60 };
            /* Not the computer's /dev/null: among the requests are those that change a file's rights. */
            if (!only)
                for (int i = 0; i < 3; i++)
                    dup2(syscall(SYS_memfd_create, "nothing", 0), i);
            file = open("anything", O_RDWR | O_CREAT | O_LARGEFILE, 0600);
            setrlimit(RLIMIT_NOFILE, &limit);
            signal(SIGPIPE, SIG_IGN);
            seed = number * 77 + 5;
            for (int i = 0; i < ROUNDS; i++) {
                long a[6];
                fill();
                for (int k = 0; k < 6; k++)
                    a[k] = value();
                errno = 0;
                long answer = syscall(number, a[0], a[1], a[2], a[3], a[4], a[5]);
                answers[i] = errno ? errno : -1;
                if (only)
                    printf("%d: %lx %lx %lx %lx %lx %lx = %ld %s\n", i, a[0], a[1], a[2], a[3], a[4], a[5], answer, strerror(errno));
            }
            _exit(0);
        }
        /* It may hold every signal back but the one that ends it. */
        int status = 0, ended = 0;
        for (int i = 0; i < 200 && !(ended = waitpid(child, &status, WNOHANG)); i++)
            usleep(10000);
        if (!ended) {
            kill(child, SIGKILL);
            waitpid(child, &status, 0);
        }
        printf("%d%s:", number, ended ? "" : " waits");
        for (int i = 0; i < ROUNDS && answers[i]; i++)
            answers[i] < 0 ? printf(" .") : IS_IN(number, other_order) ? printf(" x") : printf(" %d", answers[i]);
        status = answers[ROUNDS];
        status && ended ? printf(" ended with %x\n", status) : printf("\n");
        unlink("anything");
        fflush(stdout);
    }
    return 0;
}
