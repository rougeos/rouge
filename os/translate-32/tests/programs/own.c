/* The program's own file, by every way there; and sending from a file past what 32 bits can tell. */
#include "show.h"
#include <fcntl.h>
#include <sys/sendfile.h>
#include <sys/stat.h>
#include <sys/wait.h>

/* Whether the answer is the program's own file. */
static void same(const char *way, int folder, const char *path, ino_t own)
{
    struct stat64 stat;
    int file = openat(folder, path, O_RDONLY);
    int is_it = file >= 0 && !fstat64(file, &stat) && stat.st_ino == own;
    printf("%s: %s\n", way, is_it ? "own file" : file < 0 ? strerrorname_np(errno) : "ANOTHER FILE");
    close(file);
}

static void every_way(const char *program)
{
    struct stat64 stat;
    stat64(program, &stat);
    ino_t own = stat.st_ino;
    char text[64], here[4096];
    getcwd(here, sizeof here);
    same("plain", AT_FDCWD, "/proc/self/exe", own);
    same("a dot", AT_FDCWD, "/proc/self/./exe", own);
    same("two strokes", AT_FDCWD, "/proc//self//exe", own);
    same("there and back", AT_FDCWD, "/proc/self/../self/exe", own);
    snprintf(text, sizeof text, "/proc/%d/exe", getpid());
    same("by number", AT_FDCWD, text, own);
    int proc = open("/proc", O_PATH | O_DIRECTORY), self = open("/proc/self", O_PATH | O_DIRECTORY);
    same("below /proc", proc, "self/exe", own);
    same("in the folder", self, "exe", own);
    same("in the folder, a dot", self, "./exe", own);
    chdir("/proc");
    same("from /proc", AT_FDCWD, "self/exe", own);
    chdir(here);
    SHOW(syscall(SYS_openat, AT_FDCWD, "/proc/self/task/self/exe", O_RDONLY));

    struct { unsigned long long flags, mode, resolve; } how = { O_RDONLY };
    int file = syscall(437 /* openat2 */, AT_FDCWD, "/proc/self/exe", &how, sizeof how);
    HOLDS(file >= 0 && !fstat64(file, &stat) && stat.st_ino == own);
    how.resolve = 2 /* no such links */;
    SHOW(syscall(437, AT_FDCWD, "/proc/self/exe", &how, sizeof how));
    SHOW(access("/proc/self/exe", R_OK | X_OK));
    SHOW(syscall(SYS_faccessat, AT_FDCWD, "/proc/self/./exe", R_OK));
    SHOW(syscall(SYS_faccessat2, AT_FDCWD, "/proc/self/exe", R_OK, 0));
    SHOW(open("/proc/self/exe", O_WRONLY));
    SHOW(open("/proc/self/exe", O_RDWR | O_TRUNC));
}

/* A copy of this program, which is renamed, and another file put where it was. */
static void renamed_copy(const char *program)
{
    int from = open(program, O_RDONLY), to = open("copy", O_WRONLY | O_CREAT | O_TRUNC, 0700);
    while (sendfile(to, from, 0, 1 << 20) > 0)
        ;
    close(from);
    close(to);
    pid_t child = fork();
    if (!child) {
        execl("copy", "copy", "renamed", (char *)0);
        _exit(9);
    }
    int status;
    waitpid(child, &status, 0);
    NUMBER("the copy ended with", status);
}

static int has_been_renamed(void)
{
    struct stat64 stat, other;
    stat64("copy", &stat);
    SHOW(rename("copy", "moved"));
    int file = open("copy", O_WRONLY | O_CREAT, 0700);
    write(file, "another", 7);
    fstat64(file, &other);
    close(file);
    /* The kernel gives the file that runs. Where it cannot be found by its name any more, nothing is as
       good; another file is not. */
    file = open("/proc/self/exe", O_RDONLY);
    struct stat64 found;
    HOLDS(file < 0 || (!fstat64(file, &found) && found.st_ino == stat.st_ino && found.st_ino != other.st_ino));
    return 0;
}

static void sending(void)
{
    int from = open64("large", O_RDWR | O_CREAT | O_TRUNC, 0600), to = open("part", O_RDWR | O_CREAT | O_TRUNC, 0600);
    ftruncate64(from, 3000000000LL);
    pwrite64(from, "abcd", 4, 0x7ffffffdLL);
    long at = 0x7ffffffd;
    SHOW(syscall(SYS_sendfile, to, from, &at, 10));
    NUMBER("place", at);
    SHOW(syscall(SYS_sendfile, to, from, &at, 10));
    NUMBER("place", at);
    SHOW(syscall(SYS_sendfile, to, from, &at, 0));
    SHOW(syscall(SYS_sendfile, to, -1, &at, 10));
    at = -5;
    SHOW(syscall(SYS_sendfile, to, from, &at, 10));
    at = 0x7ffffff0;
    SHOW(syscall(SYS_sendfile, to, from, &at, 0xffffffffu));
    NUMBER("place", at);
    NUMBER("sent in all", lseek(to, 0, SEEK_END));
}

int main(int argc, char **argv)
{
    if (argc > 1)
        return has_been_renamed();
    every_way(argv[0]);
    renamed_copy(argv[0]);
    sending();
    return 0;
}
