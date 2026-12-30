/* What a place lets a program ask of the kernel, of the requests on which the translator leans or which it
   passes on. A 64-bit program, run in an app's sandbox and outside one (os/tests/translate-32-sandbox-guest.py). */
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <stdio.h>
#include <string.h>
#include <sys/personality.h>
#include <sys/syscall.h>
#include <sys/wait.h>
#include <unistd.h>

static void say(const char *name, long answer)
{
    printf("%s: %s\n", name, answer == -1 ? strerrorname_np(errno) : "works");
    fflush(stdout);
}

static void there(const char *path)
{
    printf("%s: %s\n", path, access(path, F_OK) ? "not there" : "there");
}

int main(void)
{
    char line[256];
    FILE *status = fopen("/proc/self/status", "r");
    while (status && fgets(line, sizeof line, status))
        if (!strncmp(line, "Seccomp", 7) || !strncmp(line, "NoNewPrivs", 10))
            fputs(line, stdout);
    say("personality, asked", syscall(SYS_personality, 0xffffffffL));
    say("personality, memory that is read also runs", syscall(SYS_personality, (long)READ_IMPLIES_EXEC));
    syscall(SYS_personality, 0L);
    say("modify_ldt", syscall(SYS_modify_ldt, 0, line, sizeof line));
    pid_t child = fork();
    if (!child)
        _exit(syscall(SYS_unshare, CLONE_NEWUSER) ? errno : 0);
    int how = 0;
    waitpid(child, &how, 0);
    errno = WEXITSTATUS(how);
    say("unshare a user namespace", errno ? -1 : 0);
    there("/proc/self/exe");
    there("/proc/self/fd");
    there("/proc/sys/vm/mmap_min_addr");
    there("/proc/sys/fs/binfmt_misc/rouge-translate-32");
    there("/usr/libexec/rouge-translate-32/rouge-translate-32");
    there("/run/systemd/journal/socket");
    there("/dev/shm");
    return 0;
}
