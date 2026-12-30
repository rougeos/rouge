/* Which memory may hold code: as the program's file says of its stack, and as very old files, which do not
   say it. For that it starts a copy of itself without the entry that says it. NOEXEC_PLACE names a folder of
   a file system that lets nothing run, where compare.sh could make one. */
#include "show.h"
#include <elf.h>
#include <fcntl.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/shm.h>
#include <sys/personality.h>
#include <sys/wait.h>

static char data[16];

static void try(const char *name, char *place)
{
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        signal(SIGSEGV, SIG_DFL);
        if (*(unsigned char *)place != 0xc3) /* ret; what only may be read holds it already */
            *place = 0xc3;
        ((void (*)(void))place)();
        _exit(0);
    }
    int status;
    waitpid(child, &status, 0);
    printf("%s: %s\n", name, status == 0 ? "runs" : status == SIGSEGV || status == (SIGSEGV | 0x80) ? "does not run" : "?");
}

/* A file that holds the instruction, mapped only to be read. */
static void try_file(const char *name, const char *path)
{
    int file = open(path, O_RDWR | O_CREAT | O_TRUNC, 0700);
    if (write(file, "\xc3", 1) != 1)
        puts("no file");
    char *map = mmap(0, 4096, PROT_READ, MAP_PRIVATE, file, 0);
    close(file);
    try(name, map);
}

static void all(int does_not_say)
{
    char stack[16];
    try("stack", stack);
    try("data", data);
    try("heap", malloc(16));
    try("large heap", malloc(1 << 20));
    char *map = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    try("map", map);
    mprotect(map, 4096, PROT_READ | PROT_WRITE);
    try("map, set again", map);
    mprotect(map, 4096, PROT_READ | PROT_WRITE);
    syscall(SYS_pkey_mprotect, map, 4096, PROT_READ | PROT_WRITE, -1);
    try("map, set again with a key", map);
    char *wider = mremap(map, 4096, 8192, MREMAP_MAYMOVE);
    try("map that grew", wider + 4096);
    map = wider;
    mprotect(map, 4096, PROT_READ | PROT_WRITE | PROT_EXEC);
    try("map that may", map);
    int id = shmget(IPC_PRIVATE, 4096, 0600);
    char *shared = shmat(id, 0, 0);
    shmctl(id, IPC_RMID, 0);
    try("shared memory", shared);
    try_file("map of a file", "mapped");
    const char *none = getenv("NOEXEC_PLACE");
    if (none) {
        char path[200];
        snprintf(path, sizeof path, "%s/mapped", none);
        try_file("map of a file that may not run", path);
    }
    /* A sandbox refuses the question; where it is answered, it says what the file says. */
    long now = personality(0xffffffff);
    if (now != -1 && !(now & READ_IMPLIES_EXEC) != !does_not_say)
        puts("the kernel's word on it: NO");
}

/* Writes a copy whose entry for the stack is `kind`, with `flags`, and starts it. */
static void start_copy(const char *name, unsigned kind, unsigned flags)
{
    static char file[1 << 20];
    int from = open("/proc/self/exe", O_RDONLY), to = open(name, O_WRONLY | O_CREAT | O_TRUNC, 0700);
    int size = read(from, file, sizeof file);
    Elf32_Ehdr *head = (void *)file;
    Elf32_Phdr *part = (void *)(file + head->e_phoff);
    for (int i = 0; i < head->e_phnum; i++)
        if (part[i].p_type == PT_GNU_STACK) {
            part[i].p_type = kind;
            part[i].p_flags = flags;
        }
    write(to, file, size) == size ? 0 : puts("no copy");
    close(to);
    close(from);
    printf("%s:\n", name);
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        execl(name, name, "copy", NULL);
        _exit(9);
    }
    int status;
    waitpid(child, &status, 0);
    SHOW(status);
}

int main(int count, char **arguments)
{
    all(strstr(arguments[0], "does-not-say") != 0);
    if (count > 1)
        return 0;
    start_copy("./runs-on-the-stack", PT_GNU_STACK, PF_R | PF_W | PF_X);
    start_copy("./does-not-say", PT_NULL, 0);
    return 0;
}
