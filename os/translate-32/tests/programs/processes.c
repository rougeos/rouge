/* Starting programs, what they are given, waiting for them. */
#include "show.h"
#include <elf.h>
#include <fcntl.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <spawn.h>
#include <sys/auxv.h>
#include <sys/mman.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/sysinfo.h>
#include <sys/time.h>
#include <sys/times.h>
#include <sys/utsname.h>
#include <sys/wait.h>
#include <ucontext.h>

extern char **environ;
static char *me;

static void how(const char *name, pid_t child)
{
    int status = 0;
    HOLDS(waitpid(child, &status, 0) == child);
    printf("%s: exit %d signal %d\n", name, WIFEXITED(status) ? WEXITSTATUS(status) : -1, WIFSIGNALED(status) ? WTERMSIG(status) : 0);
}

/* What this program looks like when it is started again. */
static int again(int count, char **arguments)
{
    int all = 0, longest = 0;
    for (int i = 2; i < count; i++) {
        int length = strlen(arguments[i]);
        all += length;
        if (length > longest) longest = length;
    }
    printf("again as %s: %d arguments, %d letters, longest %d, TEST=%s\n", strrchr(arguments[0], '/') ? "path" : arguments[0], count, all, longest, getenv("TEST"));
    fflush(stdout);
    return count & 127;
}

/* Started without some of the first three files, the program must not find another in their place. */
static void files_at_start(void)
{
    char *arguments[] = { me, "files", 0 };
    for (int closed = 0; closed < 8; closed++) {
        fflush(stdout);
        pid_t child = fork();
        if (!child) {
            for (int file = 0; file < 64; file++)
                if (file > 2 || closed >> file & 1)
                    close(file);
            execv(me, arguments);
            _exit(100);
        }
        printf("without %d, open are ", closed);
        how("as bits", child);
    }
}

static int open_files(void)
{
    int open = 0;
    for (int file = 0; file < 7; file++)
        if (fcntl(file, F_GETFD) >= 0)
            open |= 1 << file;
    return open;
}

static void children(void)
{
    int value = 1;
    fflush(stdout);
    pid_t child = fork();
    if (!child) { value = 2; _exit(value + 40); }
    how("fork", child);
    NUMBER("value", value);
    child = vfork();
    if (!child) { value = 3; _exit(4); }
    how("vfork", child);
    NUMBER("value", value);
    child = vfork();
    if (!child) { execl("/bin/sh", "sh", "-c", "exit 21", (char *)0); _exit(1); }
    how("a 64-bit or another program", child);
    child = fork();
    if (!child) { kill(getpid(), SIGKILL); }
    how("killed", child);
    child = fork();
    if (!child) { for (int i = 0; i < 3; i++) if (fork()) { wait(&value); _exit(WEXITSTATUS(value) + 1); } _exit(10); }
    how("children of children", child);
    child = syscall(SYS_clone, CLONE_PARENT_SETTID | SIGCHLD, 0, &value, 0, 0);
    if (!child) _exit(0);
    HOLDS(value == child);
    how("clone", child);
    SHOW(waitpid(-1, &value, 0));
}

static void becoming(void)
{
    char *few[] = { "name", "again", "one", "two", 0 }, *with[] = { "TEST=here", 0 }, **many, *text;
    pid_t child;

    setenv("TEST", "from us", 1);
    child = fork();
    if (!child) { execve(me, few, with); _exit(1); }
    how("exec", child);
    child = vfork();
    if (!child) { execv(me, few); _exit(1); }
    how("exec after vfork", child);
    /* What it answered is shown once the child has ended: both would write at once. */
    int spawned = posix_spawn(&child, me, 0, 0, few, environ);
    how("spawn", child);
    NUMBER("posix_spawn", spawned);
    child = vfork();
    if (!child) { execv("/proc/self/exe", few); _exit(1); }
    how("our own file", child);

    many = malloc(6003 * sizeof *many);
    many[0] = "many", many[1] = "again";
    for (int i = 2; i < 6002; i++) many[i] = "word";
    many[6002] = 0;
    child = vfork();
    if (!child) { execve(me, many, with); _exit(1); }
    how("many arguments", child);
    child = fork();
    if (!child) { execve(me, many, with); _exit(1); }
    how("many arguments after fork", child);
    fflush(stdout);
    child = fork();
    if (!child) {
        /* A larger stack leaves room for more of them. */
        struct rlimit stack = { 64 << 20, 64 << 20 };
        static char *more[560002];
        SHOW(setrlimit(RLIMIT_STACK, &stack));
        fflush(stdout);
        more[0] = "many", more[1] = "again";
        for (int i = 2; i < 560000; i++) more[i] = "";
        SHOW(execve(me, more, with));
        fflush(stdout);
        _exit(1);
    }
    how("very many arguments", child);
    text = malloc(100001);
    memset(text, 'a', 100000), text[100000] = 0;
    char *large[] = { "large", "again", text, 0 };
    child = fork();
    if (!child) { execve(me, large, with); _exit(1); }
    how("a large argument", child);
    free(text);
    text = malloc(300001);
    memset(text, 'a', 300000), text[300000] = 0;
    large[2] = text;
    SHOW(execve(me, large, with));
    free(text);

    int file = open(me, O_RDONLY);
    child = fork();
    if (!child) { fexecve(file, few, with); _exit(1); }
    how("an open file", child);
    fcntl(file, F_SETFD, FD_CLOEXEC);
    child = vfork();
    if (!child) { syscall(SYS_execveat, file, "", few, with, AT_EMPTY_PATH); _exit(1); }
    how("an open file that closes", child);
    close(file);

    file = open("script", O_CREAT | O_WRONLY, 0755);
    write(file, "#!/bin/sh\necho script $0 $1 $TEST\nexit 9\n", 41);
    close(file);
    child = fork();
    if (!child) { execl("./script", "x", "one", (char *)0); _exit(1); }
    how("script", child);
    SHOW(execl("nothing", "x", (char *)0));
    SHOW(execl("/proc", "x", (char *)0));
    SHOW(execve(me, (void *)8, with));
    file = open("damaged", O_CREAT | O_WRONLY, 0755);
    write(file, "\177ELF", 4);
    close(file);
    SHOW(execl("./damaged", "x", (char *)0));

    int pipes[2];
    char line[200] = "";
    pipe(pipes);
    child = fork();
    if (!child) { dup2(pipes[1], 1); close(pipes[0]); close(pipes[1]); execv(me, few); }
    close(pipes[1]);
    read(pipes[0], line, sizeof line - 1);
    printf("through a pipe: %s", line);
    how("pipe", child);
}

static void waiting(void)
{
    siginfo_t info;
    struct rusage usage;
    int status;
    pid_t child = fork();
    if (!child) _exit(17);
    SHOW(waitid(P_PID, child, &info, WEXITED | WNOWAIT));
    printf("%d %d %d %d\n", info.si_signo, info.si_code, info.si_status, info.si_pid == child);
    SHOW(syscall(SYS_waitid, P_ALL, 0, &info, WEXITED, &usage));
    printf("%d %d\n", info.si_status, usage.ru_maxrss > 0);
    child = fork();
    if (!child) { for (volatile int i = 0; i < 20000000;) i++; _exit(0); }
    SHOW(waitpid(child, &status, WNOHANG));
    HOLDS(wait4(child, &status, 0, &usage) == child);
    HOLDS(usage.ru_utime.tv_sec || usage.ru_utime.tv_usec);
    child = fork();
    if (!child) { raise(SIGSTOP); _exit(3); }
    HOLDS(waitpid(child, &status, WUNTRACED) == child);
    NUMBER("stopped by", WIFSTOPPED(status) ? WSTOPSIG(status) : 0);
    kill(child, SIGCONT);
    how("went on", child);
    SHOW(syscall(SYS_waitpid, -1, &status, 0));
    SHOW(waitid(P_ALL, 0, &info, WEXITED));
}

static void what_it_is_told(void)
{
    NUMBER("page", getauxval(AT_PAGESZ));
    NUMBER("ticks", getauxval(AT_CLKTCK));
    NUMBER("user", getauxval(AT_UID) == getuid() && getauxval(AT_EGID) == getegid());
    printf("platform %s\n", (char *)getauxval(AT_PLATFORM));
    HOLDS(strstr((char *)getauxval(AT_EXECFN), "processes"));
    HOLDS(getauxval(AT_RANDOM) && getauxval(AT_ENTRY) && getauxval(AT_BASE));
    Elf32_Phdr *segments = (void *)getauxval(AT_PHDR);
    NUMBER("segments", getauxval(AT_PHNUM));
    NUMBER("first", segments->p_type);
    NUMBER("secure", getauxval(AT_SECURE));
    HOLDS(getauxval(AT_SYSINFO_EHDR) && !memcmp((char *)getauxval(AT_SYSINFO_EHDR), "\177ELF\1", 5));
    struct utsname name;
    SHOW(uname(&name));
    puts(name.machine);
}

static void limits(void)
{
    struct rlimit limit;
    struct rlimit64 later;
    SHOW(getrlimit(RLIMIT_NOFILE, &limit));
    printf("%lu %lu\n", (long)limit.rlim_cur, (long)limit.rlim_max);
    limit.rlim_cur = 100;
    SHOW(setrlimit(RLIMIT_NOFILE, &limit));
    SHOW(syscall(SYS_getrlimit, RLIMIT_NOFILE, &limit));
    NUMBER("now", limit.rlim_cur);
    SHOW(syscall(SYS_ugetrlimit, RLIMIT_CORE, &limit));
    SHOW(syscall(SYS_ugetrlimit, RLIMIT_FSIZE, &limit));
    HOLDS(limit.rlim_cur == RLIM_INFINITY);
    SHOW(syscall(SYS_getrlimit, RLIMIT_FSIZE, &limit));
    printf("%lx\n", (long)limit.rlim_cur);
    SHOW(prlimit64(0, RLIMIT_FSIZE, 0, &later));
    HOLDS(later.rlim_cur == RLIM64_INFINITY);
    limit = (struct rlimit){ RLIM_INFINITY, RLIM_INFINITY };
    SHOW(syscall(SYS_setrlimit, RLIMIT_FSIZE, &limit));
    prlimit64(0, RLIMIT_FSIZE, 0, &later);
    HOLDS(later.rlim_cur == RLIM64_INFINITY);
    struct rusage usage;
    SHOW(getrusage(RUSAGE_SELF, &usage));
    HOLDS(usage.ru_maxrss > 0);
    struct sysinfo info;
    SHOW(sysinfo(&info));
    HOLDS(info.uptime > 0 && info.totalram > 0 && info.procs > 0 && info.mem_unit > 0);
    HOLDS((unsigned long long)info.totalram * info.mem_unit / 4096 == (unsigned)sysconf(_SC_PHYS_PAGES));
    struct tms ticks;
    HOLDS(times(&ticks) != 0 && ticks.tms_utime >= 0);
    SHOW(nice(3));
    SHOW(getpriority(PRIO_PROCESS, 0));
    SHOW(syscall(SYS_nice, 100));
    SHOW(getpriority(PRIO_PROCESS, 0));
}

struct segment { unsigned entry; unsigned long base, limit; unsigned flags; };

static int in_fs(void)
{
    int number;
    asm volatile("movl %%fs:0, %0" : "=r"(number));
    return number;
}

/* The number in a register, given back to the kernel, means the segment there: Wine does so with %fs, and
   the C library with %gs for each thread. Through the translator it is another number. */
static unsigned read_fs(void)
{
    unsigned number;
    asm volatile("mov %%fs, %0" : "=r"(number));
    return number;
}

static int here[3] = { 111, 222, 333 };

static void *in_thread(void *unused)
{
    static __thread int own = 7;
    NUMBER("a thread has its parent's %fs", in_fs());
    struct segment mine = { read_fs() >> 3, (long)(here + 2), 0xfff, 0x51 };
    SHOW(syscall(SYS_set_thread_area, &mine));
    NUMBER("and changes its own", in_fs());
    asm volatile("mov %0, %%fs" : : "r"(read_fs()));
    NUMBER("written back", in_fs());
    return (void *)(long)own;
}

static void show_segment(unsigned entry)
{
    struct segment told = { entry };
    SHOW(syscall(SYS_get_thread_area, &told));
    printf("base %s limit %lx flags %x\n", !told.base ? "0" : told.base == (long)here ? "here" : "elsewhere", told.limit, told.flags);
}

static void on_signal(int number, siginfo_t *info, void *context)
{
    ucontext_t *from = context;
    NUMBER("%fs in a handler", from->uc_mcontext.gregs[REG_FS] & 0xffff);
    NUMBER("%fs works in a handler", in_fs());
}

static void segments(void)
{
    struct segment one = { -1, (long)here, 0xfffff, 0x51 };
    NUMBER("%fs at first", read_fs());
    SHOW(syscall(SYS_set_thread_area, &one));
    NUMBER("given", one.entry);
    show_segment(one.entry);
    asm volatile("mov %0, %%fs" : : "r"(one.entry * 8 + 3));
    NUMBER("read through it", in_fs());

    /* As Wine does it. */
    one.entry = read_fs() >> 3;
    one.base = (long)(here + 1);
    SHOW(syscall(SYS_set_thread_area, &one));
    NUMBER("after a change, without a load", in_fs());
    asm volatile("mov %0, %%fs" : : "r"(read_fs()));
    NUMBER("and with one", in_fs());

    pthread_t thread;
    void *answer = 0;
    int made = pthread_create(&thread, 0, in_thread, 0);
    SHOW(pthread_join(thread, &answer));
    NUMBER("pthread_create", made);
    NUMBER("the thread's own data", (long)answer);
    NUMBER("the parent's is as it was", in_fs());
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        NUMBER("a child has it too", in_fs());
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, 0, 0);
    struct sigaction action = { .sa_sigaction = on_signal, .sa_flags = SA_SIGINFO }, before;
    sigaction(SIGUSR2, &action, &before);
    raise(SIGUSR2);
    sigaction(SIGUSR2, &before, 0);
    NUMBER("after the handler", in_fs());

    struct segment more = { -1, 0, 0, 0x51 };
    SHOW(syscall(SYS_set_thread_area, &more));
    NUMBER("one without a base", more.entry);
    more.entry = -1;
    SHOW(syscall(SYS_set_thread_area, &more));
    more.flags = 0x28;
    more.entry = 14;
    SHOW(syscall(SYS_set_thread_area, &more));
    show_segment(14);
    for (int i = 0; i < 4; i++) {
        const unsigned flags[] = { 0x50, 0x55, 0x71, 0x51 };
        struct segment wrong = { i == 3 ? 11 : 14, 0, 0xfffff, flags[i] };
        SHOW(syscall(SYS_set_thread_area, &wrong));
    }
    show_segment(11);
    asm volatile("mov %0, %%fs" : : "r"(0));
    NUMBER("cleared", read_fs());
}

static void about_itself(void)
{
    char name[17] = "";
    int number = -1;
    SHOW(prctl(PR_GET_NAME, name));
    puts(name);
    SHOW(prctl(PR_SET_NAME, "another name"));
    SHOW(prctl(PR_GET_NAME, name));
    puts(name);
    SHOW(prctl(PR_SET_PDEATHSIG, SIGUSR1));
    SHOW(prctl(PR_GET_PDEATHSIG, &number));
    NUMBER("signal", number);
    SHOW(prctl(PR_GET_DUMPABLE));
    SHOW(prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0));
    SHOW(prctl(PR_GET_NO_NEW_PRIVS, 0, 0, 0, 0));
    SHOW(prctl(PR_SET_CHILD_SUBREAPER, 1));
    SHOW(prctl(PR_GET_CHILD_SUBREAPER, &number));
    NUMBER("sees to orphans", number);
    SHOW(prctl(PR_SET_TIMERSLACK, 50000));
    SHOW(prctl(PR_GET_TIMERSLACK));
    void *memory = mmap(0, 4096, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    prctl(0x53564d41, 0, memory, 4096, "test");
    SHOW(getpgid(0) == getpgrp());
    SHOW(getsid(0) > 0 || errno == EPERM);
    segments();
    SHOW(syscall(999));
}

int main(int count, char **arguments)
{
    if (count > 1 && !strcmp(arguments[1], "again"))
        return again(count, arguments);
    if (count > 1 && !strcmp(arguments[1], "files"))
        return open_files();
    me = realpath(arguments[0], 0);
    files_at_start();
    what_it_is_told();
    children();
    becoming();
    waiting();
    limits();
    about_itself();
    return 33;
}
