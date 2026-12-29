/* The answer to a question about a quota, which is narrower for a 32-bit program; and the 64-bit lock
   commands, which the kernel takes by the old `fcntl` of x86 too. */
#include "show.h"
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/mount.h>
#include <sys/stat.h>

static void old_control(void)
{
    static const int commands[] = { 12, 13, 36, 37 };
    int file = open("locked", O_RDWR | O_CREAT, 0600);
    for (int i = 0; i < 4; i++) {
        struct { short kind, whence; long long start, length; int process; } __attribute__((packed, aligned(4)))
            lock = { .kind = F_WRLCK };
        printf("command %d\n", commands[i]);
        SHOW(syscall(SYS_fcntl, file, commands[i], &lock));
        /* A question writes its answer over what was asked. */
        lock.kind = F_WRLCK;
        SHOW(syscall(SYS_fcntl64, file, commands[i], &lock));
    }
    unlink("locked");
}

/* The answer is 68 bytes long for a 32-bit program. */
static void quota(void)
{
    mkdir("quota", 0700);
    if (mount("none", "quota", "tmpfs", 0, "usrquota")) {
        printf("a file system with quotas: not here\n");
        return;
    }
    int folder = open("quota", O_RDONLY | O_DIRECTORY);
    char *room = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    mprotect(room + 4096, 4096, PROT_NONE);
    const unsigned get = 0x800007u << 8, set = 0x800008u << 8;
    /* At the very end of what can be written. */
    char *answer = room + 4096 - 68;
    memset(room, 0x5a, 4096);
    SHOW(syscall(443, folder, get, 1234, answer));
    SHOW(syscall(443, folder, set, 1234, answer));
    /* With something behind it, which stays. */
    memset(room, 0x5a, 4096);
    SHOW(syscall(443, folder, get, 1234, room));
    NUMBER("behind the answer", *(unsigned *)(room + 68));
    SHOW(syscall(443, folder, get, 1234, room + 4096));
    close(folder);
    umount2("quota", MNT_DETACH);
    rmdir("quota");
}

int main(void)
{
    old_control();
    quota();
    return 0;
}
