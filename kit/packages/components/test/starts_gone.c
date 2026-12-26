/* For starts_gone.py, preloaded into the app and so into its children: a death by a fault or an
   abort leaves a file in $STARTS_CRASH_DIR naming the process, its thread and the signal, so that a
   child's death is counted too. With STARTS_STACKS=1 (never on a public runner) the stack and the
   maps go into the file. STARTS_PLANT_MS: a fault of its own that long after the addon is loaded,
   to show that a fault is seen. Node puts every signal back to its default as it starts, so the
   handlers go in again as the addon is loaded. */
#define _GNU_SOURCE
#include <dirent.h>
#include <dlfcn.h>
#include <execinfo.h>
#include <fcntl.h>
#include <pthread.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/syscall.h>
#include <unistd.h>

static char dir[400];

static void ask_the_others(void) {
    pid_t me = (pid_t)syscall(SYS_gettid);
    DIR *tasks = opendir("/proc/self/task");
    if (!tasks) return;
    for (struct dirent *e; (e = readdir(tasks));) {
        pid_t tid = (pid_t)atoi(e->d_name);
        if (tid > 0 && tid != me) syscall(SYS_tgkill, getpid(), tid, SIGRTMIN + 3);
    }
    closedir(tasks);
    usleep(300000);
}

static void on_fault(int sig) {
    char path[480], line[128], thread[17] = {0}, buf[4096];
    prctl(PR_GET_NAME, thread);
    snprintf(path, sizeof path, "%s/%d", dir, (int)getpid());
    int out = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0600);
    if (out >= 0) {
        int comm = open("/proc/self/comm", O_RDONLY);
        ssize_t n = comm >= 0 ? read(comm, buf, 64) : 0;
        if (comm >= 0) close(comm);
        while (n > 0 && buf[n - 1] == '\n') n--;
        if (write(out, buf, n > 0 ? n : 0) < 0) {}
        int len = snprintf(line, sizeof line, "|%s|%d\n", thread, sig);
        if (write(out, line, len) < 0) {}
        if (getenv("STARTS_STACKS")) {
            void *frames[96];
            backtrace_symbols_fd(frames, backtrace(frames, 96), out);
            int maps = open("/proc/self/maps", O_RDONLY);
            while (maps >= 0 && (n = read(maps, buf, sizeof buf)) > 0)
                if (write(out, buf, n) < 0) break;
            if (maps >= 0) close(maps);
        }
        close(out);
    }
    /* Where the other threads were: what the one that died was run over by. */
    if (getenv("STARTS_STACKS")) ask_the_others();
    signal(sig, SIG_DFL);
    raise(sig);
}

/* Asked of each thread of a hung app (STARTS_STACKS=1): its name and stack, and it goes on. */
static void on_ask(int sig) {
    char path[480], thread[17] = {0}, line[64];
    void *frames[96];
    prctl(PR_GET_NAME, thread);
    snprintf(path, sizeof path, "%s/hang-%d", dir, (int)getpid());
    int out = open(path, O_WRONLY | O_CREAT | O_APPEND, 0600);
    if (out < 0) return;
    int len = snprintf(line, sizeof line, "== %s %d\n", thread, (int)syscall(SYS_gettid));
    if (write(out, line, len) < 0) {}
    backtrace_symbols_fd(frames, backtrace(frames, 96), out);
    int maps = open("/proc/self/maps", O_RDONLY);
    char buf[4096];
    ssize_t n;
    while (maps >= 0 && (n = read(maps, buf, sizeof buf)) > 0)
        if (write(out, buf, n) < 0) break;
    if (maps >= 0) close(maps);
    close(out);
    (void)sig;
}

static void install(void) {
    const char *d = getenv("STARTS_CRASH_DIR");
    if (!d) return;
    snprintf(dir, sizeof dir, "%s", d);
    const int faults[] = {SIGSEGV, SIGBUS, SIGILL, SIGFPE, SIGABRT, SIGTRAP};
    for (size_t i = 0; i < sizeof faults / sizeof *faults; i++) {
        struct sigaction a;
        memset(&a, 0, sizeof a);
        a.sa_handler = on_fault;
        a.sa_flags = SA_NODEFER;
        sigaction(faults[i], &a, NULL);
    }
    if (getenv("STARTS_STACKS")) {
        struct sigaction a;
        memset(&a, 0, sizeof a);
        a.sa_handler = on_ask;
        a.sa_flags = SA_RESTART;
        sigaction(SIGRTMIN + 3, &a, NULL);
    }
}

__attribute__((constructor)) static void at_load(void) { install(); }

static void *plant(void *ms) {
    usleep((useconds_t)(long)ms * 1000);
    *(volatile int *)0 = 1;
    return NULL;
}

void *dlopen(const char *file, int mode) {
    static void *(*real)(const char *, int);
    if (!real) real = (void *(*)(const char *, int))dlsym(RTLD_NEXT, "dlopen");
    void *handle = real(file, mode);
    if (file && strstr(file, ".node")) {
        install();
        const char *ms = getenv("STARTS_PLANT_MS");
        pthread_t t;
        if (ms && pthread_create(&t, NULL, plant, (void *)atol(ms)) == 0) pthread_detach(t);
    }
    return handle;
}
