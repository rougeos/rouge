/* Files and folders. */
#include "show.h"
#include <dirent.h>
#include <fcntl.h>
#include <pthread.h>
#include <sys/file.h>
#include <sys/mount.h>
#include <sys/sendfile.h>
#include <sys/stat.h>
#include <sys/statfs.h>
#include <sys/uio.h>
#include <sys/vfs.h>
#include <sys/wait.h>
#include <sys/xattr.h>
#include <utime.h>

static char here[4096];

static void what_is_told_of_a_file(void)
{
    struct stat64 stat;
    struct statx more;
    /* The kernel's first form, which the C library no longer asks for. */
    struct { unsigned dev, ino; unsigned short mode, nlink, uid, gid; unsigned rdev, size, blksize, blocks, times[6], unused[2]; } old;

    int file = open("told", O_RDWR | O_CREAT | O_TRUNC, 0640);
    SHOW(write(file, "0123456789", 10));
    SHOW(fstat64(file, &stat));
    printf("size %lld mode %o links %d blocks %lld\n", (long long)stat.st_size, stat.st_mode, (int)stat.st_nlink, (long long)stat.st_blocks);
    HOLDS(stat.st_ino != 0 && stat.st_mtime > 1600000000);
    SHOW(syscall(SYS_stat, "told", &old));
    printf("size %u mode %o links %d\n", old.size, old.mode, old.nlink);
    HOLDS(old.ino == (unsigned)stat.st_ino);
    SHOW(symlink("told", "link"));
    SHOW(lstat64("link", &stat));
    printf("size %lld mode %o\n", (long long)stat.st_size, stat.st_mode);
    SHOW(syscall(SYS_lstat, "link", &old));
    printf("size %u mode %o\n", old.size, old.mode);
    SHOW(syscall(SYS_fstat, file, &old));
    SHOW(fstatat64(AT_FDCWD, "link", &stat, 0));
    printf("size %lld\n", (long long)stat.st_size);
    SHOW(statx(AT_FDCWD, "told", 0, STATX_SIZE, &more));
    printf("size %lld\n", (long long)more.stx_size);
    SHOW(stat64("nothing", &stat));
    SHOW(stat64((char *)8, &stat));
    SHOW(syscall(SYS_stat64, "told", 8));
    SHOW(stat64("/dev/null", &stat));
    printf("device %llx\n", (unsigned long long)stat.st_rdev);
    close(file);
}

static void places_in_a_file(void)
{
    char text[32] = "";
    loff_t place;
    int file = open64("places", O_RDWR | O_CREAT | O_TRUNC, 0600), other = open("other", O_RDWR | O_CREAT | O_TRUNC, 0600);

    SHOW(write(file, "abcdefghij", 10));
    SHOW(lseek(file, -3, SEEK_END));
    SHOW(read(file, text, 10));
    HOLDS(!memcmp(text, "hij", 3));
    SHOW(lseek(file, -30, SEEK_END));
    SHOW(lseek64(file, 5000000000LL, SEEK_SET) == 5000000000LL);
    SHOW(write(file, "far", 3));
    SHOW(lseek(file, 0, SEEK_CUR));
    SHOW(pread64(file, text, 3, 5000000000LL));
    HOLDS(!memcmp(text, "far", 3));
    SHOW(pwrite64(file, "FAR", 3, 5000000000LL));
    SHOW(pread64(file, text, 3, -1));
    SHOW(ftruncate64(file, 6000000000LL));
    SHOW(truncate64("places", 5000000001LL));
    NUMBER("size", lseek64(file, 0, SEEK_END));
    SHOW(syscall(SYS_ftruncate, file, 20));
    SHOW(syscall(SYS_truncate, "places", -1));
    NUMBER("size", lseek64(file, 0, SEEK_END));
    SHOW(fallocate64(file, 0, 0, 100));
    SHOW(fallocate64(file, 0, -5, 100));
    SHOW(posix_fadvise64(file, 0, 5000000000LL, POSIX_FADV_SEQUENTIAL));
    SHOW(posix_fadvise64(file, 0, 0, 77));
    SHOW(readahead(file, 0, 10));
    SHOW(sync_file_range(file, 0, 0, SYNC_FILE_RANGE_WRITE));
    lseek(file, 0, SEEK_SET);
    off_t from = 2;
    SHOW(sendfile(other, file, &from, 4));
    NUMBER("from", from);
    loff_t long_from = 1;
    SHOW(sendfile64(other, file, &long_from, 4));
    NUMBER("from", long_from);
    SHOW(sendfile64(other, file, 0, 3));
    place = 0;
    SHOW(copy_file_range(file, &place, other, 0, 5, 0));
    NUMBER("place", place);
    NUMBER("size", lseek64(other, 0, SEEK_END));
    close(file);
    close(other);
}

static void several_pieces(void)
{
    char a[4] = "", b[8] = "";
    struct iovec out[] = { { "one", 3 }, { "", 0 }, { "three", 5 } }, in[] = { { a, 3 }, { b, 8 } };
    struct iovec bad[] = { { (void *)8, 4 } };
    int file = open("pieces", O_RDWR | O_CREAT | O_TRUNC, 0600);

    SHOW(writev(file, out, 3));
    SHOW(pwritev64(file, out, 3, 8));
    lseek(file, 0, SEEK_SET);
    SHOW(readv(file, in, 2));
    printf("%.3s %.5s\n", a, b);
    SHOW(preadv64(file, in, 2, 8));
    SHOW(preadv2(file, in, 2, 8, RWF_HIPRI));
    SHOW(preadv2(file, in, 2, -1, 0));
    SHOW(pwritev2(file, out, 1, 0, RWF_APPEND));
    SHOW(writev(file, bad, 1));
    SHOW(writev(file, out, -1));
    SHOW(writev(file, out, 1025));
    SHOW(readv(file, (void *)8, 1));
    close(file);
    int pipes[2];
    SHOW(pipe(pipes));
    SHOW(vmsplice(pipes[1], out, 3, 0));
    SHOW(read(pipes[0], b, 8));
    close(pipes[0]);
    close(pipes[1]);
}

static void locks(void)
{
    struct flock lock = { F_WRLCK, SEEK_SET, 1, 5, 0 };
    struct flock64 far = { F_WRLCK, SEEK_SET, 5000000000LL, 7, 0 };
    int file = open("locks", O_RDWR | O_CREAT | O_TRUNC, 0600), again = open("locks", O_RDWR);

    SHOW(fcntl(file, F_SETLK, &lock));
    SHOW(fcntl(file, F_SETLK64, &far));
    if (!fork()) {
        lock = (struct flock){ F_RDLCK, SEEK_SET, 0, 0, 0 };
        SHOW(fcntl(file, F_GETLK, &lock));
        printf("%d %d %ld %ld %d\n", lock.l_type, lock.l_whence, (long)lock.l_start, (long)lock.l_len, lock.l_pid == getppid());
        far = (struct flock64){ F_RDLCK, SEEK_SET, 4000000000LL, 0, 0 };
        SHOW(fcntl(file, F_GETLK64, &far));
        printf("%d %lld %lld\n", far.l_type, (long long)far.l_start, (long long)far.l_len);
        lock = (struct flock){ F_RDLCK, SEEK_SET, 4000, 0, 0 };
        SHOW(syscall(SYS_fcntl64, file, F_GETLK, &lock));
        SHOW(fcntl(file, F_SETLK, &lock));
        exit(0);
    }
    wait(0);
    far = (struct flock64){ F_WRLCK, SEEK_SET, 10, 10, 0 };
    SHOW(syscall(SYS_fcntl64, file, F_OFD_SETLK, &far));
    far = (struct flock64){ F_WRLCK, SEEK_SET, 0, 0, 0 };
    SHOW(syscall(SYS_fcntl64, again, F_OFD_GETLK, &far));
    printf("%d %lld %lld\n", far.l_type, (long long)far.l_start, (long long)far.l_len);
    SHOW(flock(file, LOCK_EX));
    SHOW(flock(again, LOCK_EX | LOCK_NB));
    SHOW(fcntl(file, F_GETFD));
    SHOW(fcntl(file, F_DUPFD_CLOEXEC, 50));
    SHOW(fcntl(50, F_GETFD));
    SHOW(fcntl(file, 9999));
    close(file);
    close(again);
    close(50);
}

struct first_entry { unsigned long ino, next; unsigned short length; char name[]; };

static int compare(const void *a, const void *b)
{
    return strcmp(*(char **)a, *(char **)b);
}

/* Reads a folder three ways, goes back to a place in it, and shows the names in order. */
static void folders(const char *where)
{
    char path[64], *names[400];
    static char entries[65536];
    int count = 0, length, all = 0;

    mkdir(where, 0700);
    for (int i = 0; i < 300; i++) {
        sprintf(path, "%s/entry-%d-%.*s", where, i, i % 9, "xxxxxxxxx");
        close(open(path, O_CREAT, 0600));
    }
    DIR *folder = opendir(where);
    for (struct dirent *entry; errno = 0, entry = readdir(folder);)
        names[count++] = strdup(entry->d_name);
    NUMBER("error", errno);
    NUMBER("entries", count);
    qsort(names, count, sizeof *names, compare);
    unsigned sum = 0;
    for (int i = 0; i < count; i++)
        for (char *c = names[i]; *c; c++)
            sum = sum * 31 + *c;
    NUMBER("sum of the names", sum);

    rewinddir(folder);
    long place = 0;
    char after[64] = "";
    for (int i = 0; i < 100; i++) {
        struct dirent *entry = readdir(folder);
        if (i == 49)
            place = telldir(folder);
        if (i == 50)
            strcpy(after, entry->d_name);
    }
    seekdir(folder, place);
    HOLDS(!strcmp(readdir(folder)->d_name, after));
    closedir(folder);

    int file = open(where, O_RDONLY | O_DIRECTORY);
    while ((length = syscall(SYS_getdents, file, entries, sizeof entries)) > 0)
        for (int at = 0; at < length;) {
            struct first_entry *entry = (void *)(entries + at);
            int i;
            for (i = 0; i < count && strcmp(names[i], entry->name); i++) ;
            all += i < count && entries[at + entry->length - 1] == (entry->name[0] == '.' ? DT_DIR : DT_REG);
            at += entry->length;
        }
    NUMBER("in the first form", all);
    SHOW(syscall(SYS_getdents, file, entries, 1));
    lseek(file, 0, SEEK_SET);
    SHOW(syscall(SYS_getdents, file, entries, 8));
    close(file);
}

static void times(void)
{
    struct stat64 stat;
    struct utimbuf first = { 1000, 2000 };
    struct timeval two[2] = { { 3000, 5 }, { 4000, 6 } };
    struct timespec finest[2] = { { 5000, 7 }, { 0, UTIME_OMIT } };
    struct { long long seconds, nanoseconds; } later[2] = { { 6000, 8 }, { 5000000000LL, 9 } };

    close(open("times", O_CREAT, 0600));
#define TIMES() (stat64("times", &stat), printf("%lld.%ld %lld.%ld\n", (long long)stat.st_atim.tv_sec, stat.st_atim.tv_nsec, (long long)stat.st_mtim.tv_sec, stat.st_mtim.tv_nsec))
    SHOW(syscall(SYS_utime, "times", &first)); TIMES();
    SHOW(syscall(SYS_utimes, "times", two)); TIMES();
    SHOW(syscall(SYS_futimesat, AT_FDCWD, "times", two)); TIMES();
    SHOW(syscall(SYS_utimensat, AT_FDCWD, "times", finest, 0)); TIMES();
    SHOW(syscall(412, AT_FDCWD, "times", later, 0));
    struct statx more;
    statx(AT_FDCWD, "times", 0, STATX_ALL, &more);
    NUMBER("beyond 2038", more.stx_mtime.tv_sec);
    SHOW(syscall(SYS_utime, "times", 0));
}

static void disks(void)
{
    struct statfs first;
    struct statfs64 later;
    SHOW(statfs("/proc", &first));
    printf("%lx %ld %ld\n", (long)first.f_type, (long)first.f_bsize, (long)first.f_namelen);
    SHOW(statfs64("/proc", &later));
    printf("%lx %lld\n", (long)later.f_type, (long long)later.f_blocks);
    SHOW(syscall(SYS_statfs64, "/proc", 80, &later));
    int file = open(".", O_RDONLY);
    SHOW(fstatfs(file, &first));
    SHOW(fstatfs64(file, &later));
    HOLDS(later.f_blocks > 0 && later.f_bfree <= later.f_blocks);
    close(file);
}

/* Every way that leads there. Requests that do not follow links are answered of the link itself, which
   older C libraries' realpath() goes by. */
static void ways_to_own_file(const char *who)
{
    char own[4096], answer[4096], path[96];
    int length = readlink("/proc/self/exe", own, sizeof own - 1);
    own[length] = 0;
    int process = getpid(), thread = syscall(SYS_gettid), before = open(".", O_RDONLY);
    const char *forms[] = { "/proc/%d/exe", "/proc/self/task/%d/exe", "/proc/thread-self/exe", "/proc/%d/task/%d/exe", "/proc/1/exe/none" };
    printf("%s\n", who);
    for (int i = 0; i < 5; i++) {
        struct stat64 stat;
        struct statx more;
        if (i == 3) sprintf(path, forms[i], process, thread);
        else sprintf(path, forms[i], thread);
        memset(answer, 0, sizeof answer);
        printf("way %d: read %s,", i, readlink(path, answer, sizeof answer - 1) < 0 ? strerrorname_np(errno) : strcmp(answer, own) ? "ANOTHER" : "own");
        printf(" real %s,", !realpath(path, answer) ? strerrorname_np(errno) : strcmp(answer, own) ? "ANOTHER" : "own");
        printf(" of the link %s", lstat64(path, &stat) ? strerrorname_np(errno) : S_ISLNK(stat.st_mode) ? "a link" : "NOT A LINK");
        printf(" %s", fstatat64(AT_FDCWD, path, &stat, AT_SYMLINK_NOFOLLOW) ? strerrorname_np(errno) : S_ISLNK(stat.st_mode) ? "a link" : "NOT A LINK");
        printf(" %s", statx(AT_FDCWD, path, AT_SYMLINK_NOFOLLOW, STATX_MODE, &more) ? strerrorname_np(errno) : S_ISLNK(more.stx_mode) ? "a link" : "NOT A LINK");
        int file = open(path, O_RDONLY | O_NOFOLLOW);
        printf(", opened %s\n", file < 0 ? strerrorname_np(errno) : "THOUGH A LINK");
        close(file);
    }
    /* From a folder, and by the link when that is what is open. */
    int folder = open("/proc/self", O_PATH | O_DIRECTORY), link = openat(folder, "exe", O_PATH | O_NOFOLLOW);
    memset(answer, 0, sizeof answer);
    SHOW(readlinkat(folder, "exe", answer, sizeof answer - 1) == length && !strcmp(answer, own));
    memset(answer, 0, sizeof answer);
    SHOW(readlinkat(link, "", answer, sizeof answer - 1) == length && !strcmp(answer, own));
    struct stat64 one, other;
    SHOW(fstatat64(folder, "exe", &one, 0));
    stat64(own, &other);
    HOLDS(one.st_ino == other.st_ino);
    fchdir(folder);
    memset(answer, 0, sizeof answer);
    SHOW(readlink("exe", answer, sizeof answer - 1) == length && !strcmp(answer, own));
    fchdir(before);
    SHOW(readlink("exe", answer, 1));
    close(before);
    close(folder);
    close(link);
}

static void *other_thread(void *nothing)
{
    ways_to_own_file("another thread");
    return nothing;
}

static void the_programs_own_file(void)
{
    char by_self[4096], by_number[4096], path[64];
    memset(by_self, 0, sizeof by_self);
    memset(by_number, 0, sizeof by_number);
    WORKS(readlink("/proc/self/exe", by_self, sizeof by_self - 1));
    sprintf(path, "/proc/%d/exe", getpid());
    WORKS(readlink(path, by_number, sizeof by_number - 1));
    HOLDS(!strcmp(by_self, by_number));
    printf("%s\n", strrchr(by_self, '/'));
    WORKS(readlinkat(AT_FDCWD, "/proc/self/exe", by_number, 5));
    HOLDS(!strncmp(by_self, by_number, 5));
    SHOW(readlink("/proc/self/exe", by_self, 0));
    int file = open("/proc/self/exe", O_RDONLY);
    SHOW(pread(file, by_self, 5, 0));
    HOLDS(!memcmp(by_self, "\177ELF\1", 5));
    struct stat64 a, b;
    stat64("/proc/self/exe", &a);
    fstat64(file, &b);
    HOLDS(a.st_ino == b.st_ino);
    close(file);
    ways_to_own_file("first thread");
    pthread_t thread;
    pthread_create(&thread, 0, other_thread, 0);
    pthread_join(thread, 0);
}

static void other_requests(void)
{
    char text[8] = "";
    SHOW(mkdir("folder", 0755));
    SHOW(rename("told", "folder/told"));
    SHOW(link("folder/told", "again"));
    SHOW(unlink("again"));
    SHOW(rmdir("folder"));
    SHOW(chmod("folder/told", 0600));
    SHOW(access("folder/told", X_OK));
    SHOW(mknod("pipe", S_IFIFO | 0600, 0));
    SHOW(umask(022));
    SHOW(umask(022));
    SHOW(setxattr("folder/told", "user.test", "value", 5, 0) == 0 || errno == EOPNOTSUPP);
    SHOW(chdir("folder"));
    HOLDS(getcwd(here, sizeof here) && !strcmp(strrchr(here, '/'), "/folder"));
    SHOW(chdir(".."));
    SHOW(open("nothing", O_RDONLY));
    SHOW(open("told", O_RDONLY | O_DIRECTORY));
    SHOW(read(99, text, 1));
    SHOW(write(1, (void *)8, 4));
    SHOW(close(99));
}

int main(void)
{
    char folder[] = "files.XXXXXX";
    if (!mkdtemp(folder) || chdir(folder))
        return perror(folder), 1;
    what_is_told_of_a_file();
    places_in_a_file();
    several_pieces();
    locks();
    folders("many");
    times();
    disks();
    the_programs_own_file();
    other_requests();
    return 0;
}
