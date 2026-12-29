/* What must stay where it is: no request may take away or write over memory that it does not name. */
#include "show.h"
#include <sys/ipc.h>
#include <sys/mman.h>
#include <sys/shm.h>
#include <sys/wait.h>

#define PAGE 4096
#define ANYWHERE (MAP_PRIVATE | MAP_ANONYMOUS)

static char *pages(int count)
{
    return mmap(0, count * PAGE, PROT_READ | PROT_WRITE, ANYWHERE, -1, 0);
}

/* The bare request: the C library fills in the place only when it is told to. */
static void *move(void *old, unsigned old_length, unsigned new_length, unsigned flags, void *to)
{
    return (void *)syscall(SYS_mremap, old, old_length, new_length, flags, to);
}

static void refused_moves(void)
{
    char *a = pages(1), *b = pages(1);
    a[0] = 'a';
    b[0] = 'b';
    SHOW((long)move(a, PAGE, PAGE, MREMAP_FIXED, b));
    HOLDS(a[0] == 'a' && b[0] == 'b');
    SHOW((long)move(a, PAGE, PAGE, 0x100, 0));
    SHOW((long)move(a, PAGE, 2 * PAGE, 0x100 | MREMAP_MAYMOVE, 0));
    SHOW((long)move(a, PAGE, PAGE, MREMAP_DONTUNMAP, 0));
    SHOW((long)move(a, PAGE, 2 * PAGE, MREMAP_MAYMOVE | MREMAP_DONTUNMAP, 0));
    char *gone = pages(1);
    munmap(gone, PAGE);
    SHOW((long)move(gone, PAGE, 2 * PAGE, 0, 0));
    SHOW((long)move(gone, PAGE, 2 * PAGE, MREMAP_MAYMOVE, 0));
    HOLDS(a[0] == 'a' && b[0] == 'b');
}

/* A page of the program's own inside shared memory that is then taken away. */
static void own_page_in_shared_memory(void)
{
    int id = shmget(IPC_PRIVATE, 2 * PAGE, IPC_CREAT | 0600);
    char *shared = shmat(id, 0, 0);
    shmctl(id, IPC_RMID, 0);
    char *own = mmap(shared + PAGE, PAGE, PROT_READ | PROT_WRITE, ANYWHERE | MAP_FIXED, -1, 0);
    HOLDS(own == shared + PAGE);
    strcpy(own, "kept");
    SHOW(shmdt(shared));
    /* Two pages of which the first cannot grow where it is. */
    char *grows = pages(2);
    mprotect(grows + PAGE, PAGE, PROT_READ);
    char *moved = mremap(grows, PAGE, 2 * PAGE, MREMAP_MAYMOVE);
    HOLDS(moved != MAP_FAILED && moved != grows);
    HOLDS(!strcmp(own, "kept"));
    for (int i = 0; i < 8; i++)
        pages(2);
    HOLDS(!strcmp(own, "kept"));
}

/* Every place that shared memory had is free again, however many are attached. */
static void many_attached(void)
{
    int small = shmget(IPC_PRIVATE, PAGE, IPC_CREAT | 0600), large = shmget(IPC_PRIVATE, 16 << 20, IPC_CREAT | 0600);
    for (int i = 0; i < 128; i++)
        shmat(small, 0, 0);
    int done = 0;
    for (; done < 400; done++) {
        char *at = shmat(large, 0, 0);
        if (at == (void *)-1 || shmdt(at))
            break;
    }
    NUMBER("times attached and taken away", done);
    SHOW((long)shmat(small, 0, SHM_REMAP));
    SHOW((long)shmat(small, (char *)8, SHM_REMAP | SHM_RND));
    shmctl(small, IPC_RMID, 0);
    shmctl(large, IPC_RMID, 0);
}

/* A heap that the kernel will not shrink. */
static void sealed_heap(void)
{
    unsigned long start = (syscall(SYS_brk, 0) + PAGE - 1) & ~(PAGE - 1UL);
    HOLDS(syscall(SYS_brk, start + 4 * PAGE) == (long)(start + 4 * PAGE));
    if (syscall(462 /* mseal */, start + PAGE, PAGE, 0)) {
        puts("sealing: not here");
        return;
    }
    HOLDS(syscall(SYS_brk, start) == (long)(start + 4 * PAGE));
    HOLDS(syscall(SYS_brk, 0) == (long)(start + 4 * PAGE));
    HOLDS(syscall(SYS_brk, start + 8 * PAGE) == (long)(start + 8 * PAGE));
    *(volatile char *)(start + 7 * PAGE) = 1;
}

/* In a program of its own, so that one that goes wrong does not hide the others. */
static void apart(const char *name, void (*part)(void))
{
    pid_t child = fork();
    if (!child) {
        part();
        _exit(0);
    }
    int status;
    waitpid(child, &status, 0);
    NUMBER(name, status);
}

int main(void)
{
    apart("moves ended with", refused_moves);
    apart("shared memory ended with", own_page_in_shared_memory);
    apart("many ended with", many_attached);
    apart("the heap ended with", sealed_heap);
    return 0;
}
