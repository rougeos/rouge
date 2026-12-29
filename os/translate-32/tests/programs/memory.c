/* Memory: the heap, mappings, and what may be done with them. */
#include "show.h"
#include <fcntl.h>
#include <setjmp.h>
#include <signal.h>
#include <sys/ipc.h>
#include <sys/mman.h>
#include <sys/shm.h>

#define PAGE 4096
static sigjmp_buf back;
static volatile int code, is_there;
static char *volatile touched;

static void on_fault(int signal, siginfo_t *info, void *context)
{
    code = info->si_code;
    is_there = info->si_addr == touched;
    siglongjmp(back, signal);
}

/* Which signal a read, a write or a call at this address brings. */
static void touch(const char *name, char *at, int how)
{
    touched = at;
    int signal = sigsetjmp(back, 1);
    if (!signal) {
        if (how == 'r') (void)*(volatile char *)at;
        if (how == 'w') *(volatile char *)at = 1;
        if (how == 'x') ((void (*)(void))at)();
        printf("%s %c: goes\n", name, how);
    } else
        printf("%s %c: signal %d, code %d, address %s\n", name, how, signal, code, is_there ? "right" : "WRONG");
}

static void the_heap(void)
{
    char *start = sbrk(0);
    HOLDS(sbrk(10 * PAGE) == start);
    HOLDS(sbrk(0) == start + 10 * PAGE);
    memset(start, 7, 10 * PAGE);
    HOLDS(sbrk(-9 * PAGE) == start + 10 * PAGE);
    SHOW(start[PAGE - 1]);
    touch("given back", start + 5 * PAGE, 'r');
    HOLDS(sbrk(5 * PAGE) == start + PAGE);
    SHOW(start[3 * PAGE]);
    HOLDS(syscall(SYS_brk, 0) == (long)sbrk(0));
    HOLDS(syscall(SYS_brk, 4096) == (long)sbrk(0));
    SHOW(brk((void *)0xfffff000));
}

static void mappings(void)
{
    char *a = mmap(0, 8 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    HOLDS(a != MAP_FAILED);
    for (int i = 0; i < 8; i++)
        a[i * PAGE] = i;
    SHOW(munmap(a + 3 * PAGE, PAGE));
    touch("a hole", a + 3 * PAGE, 'r');
    HOLDS(mmap(a + 3 * PAGE, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0) == a + 3 * PAGE);
    touch("read only", a + 3 * PAGE, 'w');
    SHOW(mprotect(a + 3 * PAGE, PAGE, PROT_READ | PROT_WRITE));
    touch("changed", a + 3 * PAGE, 'w');
    HOLDS(mmap(a + PAGE, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED, -1, 0) == a + PAGE);
    SHOW(a[PAGE]);
    SHOW((long)mmap(a + PAGE, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS | MAP_FIXED_NOREPLACE, -1, 0));
    HOLDS(mmap(a, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0) != a);
    SHOW(munmap(a + 1, PAGE));
    SHOW(munmap(a, 0));
    SHOW((long)mmap(0, 0, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0));
    SHOW((long)mmap(0, 0xff000000, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0));
    SHOW((long)mmap(0, PAGE, PROT_READ, MAP_PRIVATE, 99, 0));
    SHOW(madvise(a, PAGE, MADV_DONTNEED));
    SHOW(a[0]);
    unsigned char is_in[8];
    SHOW(mincore(a, 4 * PAGE, is_in));
    SHOW(msync(a, PAGE, MS_SYNC));
    SHOW(mlock(a, PAGE));
    SHOW(munlock(a, PAGE));

    char *code = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    *code = 0xc3;
    touch("not to run", code, 'x');
    mprotect(code, PAGE, PROT_READ | PROT_EXEC);
    touch("to run", code, 'x');
}

static void growing(void)
{
    char *a = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    a[0] = 1, a[PAGE] = 2;
    char *b = mremap(a, 2 * PAGE, 100 * PAGE, MREMAP_MAYMOVE);
    HOLDS(b != MAP_FAILED);
    printf("%d %d %d\n", b[0], b[PAGE], b[99 * PAGE]);
    HOLDS(mremap(b, 100 * PAGE, PAGE, 0) == b);
    touch("cut off", b + PAGE, 'r');
    char *wall = mmap(b + PAGE, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    HOLDS(wall == b + PAGE);
    SHOW((long)mremap(b, PAGE, 2 * PAGE, 0));
    char *to = mmap(0, PAGE, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    HOLDS(mremap(b, PAGE, PAGE, MREMAP_MAYMOVE | MREMAP_FIXED, to) == to);
    SHOW(to[0]);
    char *copy = mremap(to, PAGE, PAGE, MREMAP_MAYMOVE | MREMAP_DONTUNMAP, 0);
    HOLDS(copy != MAP_FAILED && copy != to);
    printf("%d %d\n", copy[0], to[0]);
    SHOW((long)mremap(to + 1, PAGE, PAGE, MREMAP_MAYMOVE));
}

static void files(void)
{
    char name[] = "memory.XXXXXX";
    int file = mkstemp64(name);
    ftruncate64(file, 5000003000LL);
    pwrite64(file, "here", 4, 4999999488LL);
    char *far = mmap64(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_SHARED, file, 4999999488LL);
    printf("%.4s\n", far);
    touch("behind the end", far + PAGE, 'r');
    memcpy(far, "HERE", 4);
    msync(far, PAGE, MS_SYNC);
    char text[5] = "";
    pread64(file, text, 4, 4999999488LL);
    puts(text);
    unsigned values[6] = { 0, PAGE, PROT_READ, MAP_PRIVATE, file, 0 };
    HOLDS(syscall(SYS_mmap, values) != -1);
    values[5] = 5;
    SHOW(syscall(SYS_mmap, values));
    int memory = memfd_create("test", MFD_CLOEXEC);
    SHOW(ftruncate(memory, PAGE));
    char *a = mmap(0, PAGE, PROT_READ | PROT_WRITE, MAP_SHARED, memory, 0), *b = mmap(0, PAGE, PROT_READ, MAP_SHARED, memory, 0);
    a[5] = 55;
    SHOW(b[5]);
    unlink(name);
}

static void shared(void)
{
    int id = shmget(IPC_PRIVATE, 5000, IPC_CREAT | 0600);
    struct shmid_ds about;
    HOLDS(id >= 0);
    char *a = shmat(id, 0, 0), *b = shmat(id, 0, SHM_RDONLY);
    HOLDS(a != (void *)-1 && b != (void *)-1 && a != b);
    strcpy(a, "shared");
    puts(b);
    touch("shared, to read", b, 'w');
    SHOW(shmctl(id, IPC_STAT, &about));
    printf("%u %u %o\n", (unsigned)about.shm_segsz, (unsigned)about.shm_nattch, about.shm_perm.mode);
    HOLDS(shmat(id, b, SHM_REMAP) == b);
    touch("shared", b, 'w');
    SHOW((long)shmat(id, a, 0));
    SHOW((long)shmat(id, a + 1, 0));
    SHOW(shmdt(a));
    touch("let go", a, 'r');
    HOLDS(shmat(id, a + 100, SHM_RND) == a);
    SHOW(shmdt(a));
    SHOW(shmdt(a));
    SHOW(shmdt(b));
    SHOW(shmctl(id, IPC_RMID, 0));
    SHOW(shmctl(id, IPC_STAT, &about));
}

/* Fills memory up in pieces, gives it back, and does so again: nothing may be lost. */
static void all_of_it(void)
{
    static char *pieces[64];
    int counts[2];
    for (int round = 0; round < 2; round++) {
        int count = 0;
        while (count < 64 && (pieces[count] = mmap(0, 64 << 20, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0)) != MAP_FAILED)
            count++;
        counts[round] = count;
        while (count)
            munmap(pieces[--count], 64 << 20);
    }
    HOLDS(counts[0] == counts[1]);
    HOLDS(counts[0] >= 58);
}

int main(void)
{
    struct sigaction action = { .sa_sigaction = on_fault, .sa_flags = SA_SIGINFO };
    sigaction(SIGSEGV, &action, 0);
    sigaction(SIGBUS, &action, 0);
    the_heap();
    mappings();
    growing();
    files();
    shared();
    all_of_it();
    touch("nothing", 0, 'r');
    touch("nothing", (char *)16, 'x');
    return 0;
}
