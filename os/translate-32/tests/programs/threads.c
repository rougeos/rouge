/* Threads: their own data, the locks between them, and how they end. */
#include "show.h"
#include <linux/futex.h>
#include <pthread.h>
#include <sched.h>
#include <semaphore.h>
#include <signal.h>
#include <sys/mman.h>
#include <sys/time.h>
#include <sys/wait.h>

static __thread int own = 5;
static __thread char large[3000];
static pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t changed = PTHREAD_COND_INITIALIZER;
static int sum, turn;
static volatile int came;

static void *add(void *count)
{
    own += (long)count;
    large[2999] = (long)count;
    for (int i = 0; i < 200; i++) {
        pthread_mutex_lock(&lock);
        sum++;
        pthread_mutex_unlock(&lock);
    }
    return (void *)(long)(own + (large[2999] != (char)(long)count));
}

static void many(void)
{
    pthread_t threads[16];
    void *answer;
    long all = 0;
    for (int round = 0; round < 12; round++) {
        for (long i = 0; i < 16; i++)
            if (pthread_create(threads + i, 0, add, (void *)i)) puts("NO thread");
        for (int i = 0; i < 16; i++) {
            pthread_join(threads[i], &answer);
            all += (long)answer;
        }
    }
    NUMBER("sum", sum);
    NUMBER("all", all);
    NUMBER("own", own);
}

static void *take_turns(void *mine)
{
    for (int i = 0; i < 100; i++) {
        pthread_mutex_lock(&lock);
        while (turn % 2 != (long)mine)
            pthread_cond_wait(&changed, &lock);
        turn++;
        pthread_cond_broadcast(&changed);
        pthread_mutex_unlock(&lock);
    }
    return 0;
}

static void turns(void)
{
    pthread_t a, b;
    pthread_create(&a, 0, take_turns, (void *)0);
    pthread_create(&b, 0, take_turns, (void *)1);
    pthread_join(a, 0);
    pthread_join(b, 0);
    NUMBER("turns", turn);
    struct timespec end;
    clock_gettime(CLOCK_REALTIME, &end);
    end.tv_nsec += 5000000;
    if (end.tv_nsec > 999999999) end.tv_sec++, end.tv_nsec -= 1000000000;
    pthread_mutex_lock(&lock);
    HOLDS(pthread_cond_timedwait(&changed, &lock, &end) == ETIMEDOUT);
    pthread_mutex_unlock(&lock);
}

/* Memory taken and given back by all at once. */
static void *churn(void *seed_)
{
    unsigned seed = (long)seed_;
    long wrong = 0;
    for (int i = 0; i < 200; i++) {
        size_t size = (rand_r(&seed) % 60 + 1) * 4096;
        char *memory = mmap(0, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
        for (size_t at = 0; at < size; at += 4096) {
            wrong += memory[at] != 0;
            memory[at] = 1;
        }
        munmap(memory, size);
    }
    return (void *)wrong;
}

static void memory(void)
{
    pthread_t threads[4];
    void *wrong;
    for (long i = 0; i < 4; i++)
        pthread_create(threads + i, 0, churn, (void *)(i + 1));
    for (int i = 0; i < 4; i++) {
        pthread_join(threads[i], &wrong);
        NUMBER("pages that were not new", (long)wrong);
    }
}

static void *hold_and_end(void *mutex)
{
    pthread_mutex_lock(mutex);
    return 0;
}

/* A lock whose holder ends is given on with a word of warning. */
static void left_locked(void)
{
    pthread_mutexattr_t kind;
    pthread_t thread;
    pthread_mutex_t *shared = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    int status;

    pthread_mutexattr_init(&kind);
    pthread_mutexattr_setrobust(&kind, PTHREAD_MUTEX_ROBUST);
    pthread_mutexattr_setpshared(&kind, PTHREAD_PROCESS_SHARED);
    pthread_mutex_init(shared, &kind);
    pthread_create(&thread, 0, hold_and_end, shared);
    pthread_join(thread, 0);
    HOLDS(pthread_mutex_lock(shared) == EOWNERDEAD);
    SHOW(pthread_mutex_consistent(shared));
    SHOW(pthread_mutex_unlock(shared));
    /* The same between programs, whichever way the holder ends. */
    for (int how = 0; how < 2; how++) {
        fflush(stdout);
        pid_t child = fork();
        if (!child) {
            pthread_mutex_lock(shared);
            if (how == 0) _exit(1);
            syscall(SYS_exit, 2);
        }
        waitpid(child, &status, 0);
        HOLDS(pthread_mutex_trylock(shared) == EOWNERDEAD);
        pthread_mutex_consistent(shared);
        pthread_mutex_unlock(shared);
    }
}

static void *register_nothing(void *unused)
{
    syscall(SYS_set_robust_list, 0, 12);
    return 0;
}

static void *hold_and_stay(void *shared)
{
    pthread_mutex_lock(shared);
    __sync_fetch_and_add(&came, 1);
    for (;;)
        pause();
}

/* Many threads, one after another, take their list of locks away again. One that comes after them holds a
   lock while the program ends. */
static void many_lists(void)
{
    pthread_mutex_t *shared = mmap(0, 4096, PROT_READ | PROT_WRITE, MAP_SHARED | MAP_ANONYMOUS, -1, 0);
    pthread_mutexattr_t kind;
    pthread_mutexattr_init(&kind);
    pthread_mutexattr_setrobust(&kind, PTHREAD_MUTEX_ROBUST);
    pthread_mutexattr_setpshared(&kind, PTHREAD_PROCESS_SHARED);
    pthread_mutex_init(shared, &kind);
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        pthread_t thread;
        for (int i = 0; i < 1100; i++) {
            if (pthread_create(&thread, 0, register_nothing, 0))
                _exit(2);
            pthread_join(thread, 0);
        }
        came = 0;
        pthread_create(&thread, 0, hold_and_stay, shared);
        while (!came)
            usleep(1000);
        _exit(0);
    }
    int status = 0;
    waitpid(child, &status, 0);
    NUMBER("ended with", status);
    HOLDS(pthread_mutex_trylock(shared) == EOWNERDEAD);
}

static void *wait_for_ever(void *pipe_)
{
    char byte;
    read(*(int *)pipe_, &byte, 1);
    return 0;
}

static void calling_off(void)
{
    pthread_t thread;
    void *answer;
    int pipes[2];
    pipe(pipes);
    pthread_create(&thread, 0, wait_for_ever, pipes);
    usleep(20000);
    SHOW(pthread_cancel(thread));
    pthread_join(thread, &answer);
    HOLDS(answer == PTHREAD_CANCELED);
}

static void on_signal(int signal) { __sync_fetch_and_add(&came, 1); }

static volatile int stop;
static void *work_on(void *which)
{
    volatile double x = 1;
    while (!stop) {
        for (int i = 0; i < 100; i++) x = x * 1.0000001;
        if ((long)which) syscall(SYS_getppid);
    }
    return 0;
}

/* Signals to threads that calculate and to threads that ask. */
static void storm(void)
{
    pthread_t threads[4];
    struct sigaction action = { .sa_handler = on_signal, .sa_flags = SA_RESTART };
    sigaction(SIGUSR1, &action, 0);
    for (long i = 0; i < 4; i++)
        pthread_create(threads + i, 0, work_on, (void *)(i % 2));
    int sent = 0;
    for (int i = 0; i < 2000; i++)
        sent += !pthread_kill(threads[i % 4], SIGUSR1);
    stop = 1;
    for (int i = 0; i < 4; i++)
        pthread_join(threads[i], 0);
    NUMBER("sent", sent);
    HOLDS(came > 0 && came <= sent);
}

static void ids(void)
{
    HOLDS(syscall(SYS_gettid) == getpid());
    int size;
    void *list;
    SHOW(syscall(SYS_get_robust_list, 0, &list, &size));
    NUMBER("size", size);
    SHOW(syscall(SYS_set_robust_list, list, 13));
    cpu_set_t set;
    CPU_ZERO(&set);
    HOLDS(syscall(SYS_sched_getaffinity, 0, sizeof set, &set) > 0);
    HOLDS(CPU_COUNT(&set) == sysconf(_SC_NPROCESSORS_ONLN));
    SHOW(syscall(SYS_sched_getaffinity, 0, 3, &set));
    /* The room must hold every processor that the computer could have, not only the ones of this thread. */
    cpu_set_t first;
    CPU_ZERO(&first);
    CPU_SET(0, &first);
    SHOW(sched_setaffinity(0, sizeof first, &first));
    SHOW(syscall(SYS_sched_getaffinity, 0, 4, &set));
    CPU_ZERO(&set);
    CPU_SET(0, &set);
    SHOW(sched_setaffinity(0, sizeof set, &set));
    NUMBER("on", sched_getcpu());
    CPU_ZERO(&set);
    SHOW(sched_setaffinity(0, sizeof set, &set));
    SHOW(sched_yield());
}

static void *end_all(void *unused)
{
    usleep(1000);
    puts("the end");
    exit(7);
}

int main(void)
{
    many();
    turns();
    memory();
    left_locked();
    many_lists();
    calling_off();
    storm();
    ids();
    pthread_t thread;
    pthread_create(&thread, 0, end_all, 0);
    for (;;)
        pause();
}
