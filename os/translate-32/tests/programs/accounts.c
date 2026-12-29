/* Accounts and groups, by numbers of 16 and of 32 bits. Shows more when it is root. */
#include "show.h"
#include <fcntl.h>
#include <grp.h>
#include <sys/fsuid.h>
#include <sys/stat.h>
#include <sys/wait.h>

static void own(void)
{
    unsigned short a, b, c;
    uid_t x, y, z;
    HOLDS(syscall(SYS_getuid) == (int)getuid() && syscall(SYS_getgid) == (int)getgid());
    HOLDS(syscall(SYS_geteuid) == (int)geteuid() && syscall(SYS_getegid) == (int)getegid());
    SHOW(syscall(SYS_getresuid, &a, &b, &c));
    SHOW(getresuid(&x, &y, &z));
    HOLDS(a == x && b == y && c == z);
    SHOW(syscall(SYS_getresgid, &a, &b, &c));
    SHOW(syscall(SYS_getresgid, 8, &b, &c));
}

static void as_root(void)
{
    struct stat64 about;
    unsigned short groups[3] = { 7, 8, 65534 }, got[8];
    gid_t later[2] = { 70000, 5 };
    close(open("mine", O_CREAT | O_RDWR, 0600));
#define OWNER() (lstat64("mine", &about), printf("%d %d\n", about.st_uid, about.st_gid))
    SHOW(syscall(SYS_chown, "mine", 12, 34)); OWNER();
    SHOW(syscall(SYS_chown, "mine", 65535, 35)); OWNER();
    SHOW(syscall(SYS_lchown, "mine", 13, 65535)); OWNER();
    int file = open("mine", O_RDWR);
    SHOW(syscall(SYS_fchown, file, 14, 36)); OWNER();
    SHOW(chown("mine", 100000, 100001)); OWNER();
    unsigned old[16];
    SHOW(syscall(SYS_stat, "mine", old));
    printf("%d %d\n", ((unsigned short *)old)[6], ((unsigned short *)old)[7]);
    SHOW(syscall(SYS_setgroups, 3, groups));
    SHOW(syscall(SYS_getgroups, 8, got));
    printf("%d %d %d\n", got[0], got[1], got[2]);
    SHOW(syscall(SYS_getgroups, 0, 0));
    SHOW(syscall(SYS_getgroups, 1, got));
    SHOW(syscall(SYS_getgroups, -1, got));
    SHOW(setgroups(2, later));
    SHOW(syscall(SYS_getgroups, 8, got));
    printf("%d %d\n", got[0], got[1]);
    SHOW(syscall(SYS_setregid, 65535, 50));
    SHOW(syscall(SYS_setresgid, 51, 52, 65535));
    printf("%d %d\n", getgid(), getegid());
    SHOW(syscall(SYS_setgid, 53));
    SHOW(syscall(SYS_setfsgid, 54));
    SHOW(syscall(SYS_setfsuid, 55));
    SHOW(syscall(SYS_setfsuid, 0));
    SHOW(syscall(SYS_setreuid, 65535, 1000));
    SHOW(syscall(SYS_setresuid, 1000, 1000, 1000));
    printf("%d %d\n", getuid(), geteuid());
    SHOW(syscall(SYS_setuid, 0));
}

int main(void)
{
    own();
    if (geteuid() == 0)
        as_root();
    return 0;
}
