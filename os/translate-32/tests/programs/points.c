/* What two readings of the translator found. Each in a process of its own, so that one that ends it does not
   hide the others. */
#include "show.h"
#include <asm/ldt.h>
#include <fcntl.h>
#include <pthread.h>
#include <stdatomic.h>
#include <signal.h>
#include <sys/auxv.h>
#include <sys/ipc.h>
#include <sys/mman.h>
#include <sys/msg.h>
#include <sys/prctl.h>
#include <sys/resource.h>
#include <sys/sem.h>
#include <sys/shm.h>
#include <sys/wait.h>

static atomic_int stop;
static volatile sig_atomic_t runs;
static void counted(int signal) { runs++; }

static void set(int signal, void *handler, int flags)
{
    struct sigaction action = { .sa_handler = handler, .sa_flags = flags };
    sigaction(signal, &action, 0);
}

static void *spinning(void *unused)
{
    while (!stop)
        ;
    return 0;
}

static void *sending(void *to)
{
    while (!stop)
        pthread_kill((pthread_t)((void **)to)[0], (int)((void **)to)[1]);
    return 0;
}

/* One thread changes what becomes of a signal while another receives it. Neither way ends the program. */
static void changing(int signal, void *other)
{
    pthread_t receiver, sender;
    set(signal, counted, SA_RESTART);
    pthread_create(&receiver, 0, spinning, 0);
    void *to[2] = { (void *)receiver, (void *)signal };
    pthread_create(&sender, 0, sending, to);
    for (int i = 0; i < 100000; i++) {
        set(signal, other, 0);
        set(signal, counted, SA_RESTART);
    }
    stop = 1;
    pthread_join(sender, 0);
    pthread_join(receiver, 0);
}

static void ignored_while_it_comes(void) { changing(SIGUSR1, SIG_IGN); }
static void default_while_it_comes(void) { changing(SIGWINCH, SIG_DFL); }

static void flags_after_a_request(void)
{
    unsigned long entry = getauxval(AT_SYSINFO);
    unsigned char carry, zero;
    int answer = SYS_getpid;
    asm volatile("cmpl $1, %%esp\n stc\n call *%3\n setc %1\n setz %2"
                 : "+a"(answer), "=q"(carry), "=q"(zero) : "r"(entry) : "cc", "memory");
    NUMBER("carry after a request", carry);
    NUMBER("zero after a request", zero);
}

static void *leaving_a_bad_list(void *unused)
{
    syscall(SYS_set_robust_list, (void *)8, 12);
    syscall(SYS_exit, 0);
    return 0;
}

static void thread_with_a_bad_list_ends(void)
{
    pthread_t thread;
    pthread_create(&thread, 0, leaving_a_bad_list, 0);
    pthread_join(thread, 0);
    puts("the others go on");
}

static void anybody_may_look(void)
{
    SHOW(prctl(PR_SET_PTRACER, PR_SET_PTRACER_ANY, 0, 0, 0));
}

static int down(int left)
{
    volatile char room[4096];
    room[0] = room[4095] = 1;
    return left ? down(left - 1) + room[0] : 0;
}

static void a_large_stack(void)
{
    struct rlimit limit = { 128 << 20, RLIM_INFINITY };
    SHOW(setrlimit(RLIMIT_STACK, &limit));
    fflush(stdout);
    execl("/proc/self/exe", "points", "deep", (char *)0);
    puts("not started");
}

/* The requests of their own for System V's objects, which say with 0x100 that they mean the later forms. */
static void controls_of_their_own(void)
{
    enum { LATER = 0x100 };
    int memory = shmget(IPC_PRIVATE, 4096, IPC_CREAT | 0600);
    int semaphores = semget(IPC_PRIVATE, 2, IPC_CREAT | 0600);
    int queue = msgget(IPC_PRIVATE, IPC_CREAT | 0600);
    /* Where the kernel's later forms have these numbers, in words. */
    enum { SIZE_AT = 9, SEMAPHORES_AT = 13, MOST_BYTES_AT = 17 };
    union { unsigned words[64]; unsigned char all[256]; } about;
    SHOW(syscall(SYS_shmctl, memory, IPC_STAT | LATER, &about));
    NUMBER("size", about.words[SIZE_AT]);
    SHOW(syscall(SYS_semctl, semaphores, 0, IPC_STAT | LATER, &about));
    NUMBER("semaphores", about.words[SEMAPHORES_AT]);
    SHOW(syscall(SYS_msgctl, queue, IPC_STAT | LATER, &about));
    NUMBER("most bytes", about.words[MOST_BYTES_AT]);
    /* The kernel takes them without it as well, and means the same. */
    memset(about.all, 0, sizeof about.all);
    SHOW(syscall(SYS_shmctl, memory, IPC_STAT, &about));
    NUMBER("size", about.words[SIZE_AT]);
    SHOW(syscall(SYS_semctl, semaphores, 0, IPC_STAT, &about));
    NUMBER("semaphores", about.words[SEMAPHORES_AT]);
    SHOW(syscall(SYS_msgctl, queue, IPC_STAT, &about));
    NUMBER("most bytes", about.words[MOST_BYTES_AT]);
    SHOW(syscall(SYS_shmctl, memory, IPC_RMID | LATER, 0));
    SHOW(syscall(SYS_semctl, semaphores, 0, IPC_RMID | LATER, 0));
    SHOW(syscall(SYS_msgctl, queue, IPC_RMID | LATER, 0));
}

/* The older request knows no places of 64 bits. */
static void long_locks_the_old_way(void)
{
    struct { short kind, whence; int start, length, process; char after[16]; } lock = { F_WRLCK };
    int file = open("locked", O_RDWR | O_CREAT, 0600);
    SHOW(syscall(SYS_fcntl, file, 12, &lock));
    SHOW(syscall(SYS_fcntl, file, 13, &lock));
    SHOW(syscall(SYS_fcntl, file, 36, &lock));
    SHOW(syscall(SYS_fcntl, file, 37, &lock));
    SHOW(syscall(SYS_fcntl64, file, F_GETFD));
}

static int told_file = -1, told_code;
static void on_ready(int signal, siginfo_t *info, void *context)
{
    told_file = info->si_fd;
    told_code = info->si_code;
}

static void told_which_file_is_ready(void)
{
    int pipes[2];
    pipe(pipes);
    struct sigaction action = { .sa_sigaction = on_ready, .sa_flags = SA_SIGINFO };
    sigaction(SIGRTMIN, &action, 0);
    fcntl(pipes[0], F_SETOWN, getpid());
    SHOW(fcntl(pipes[0], F_SETSIG, SIGRTMIN));
    fcntl(pipes[0], F_SETFL, O_ASYNC);
    write(pipes[1], "x", 1);
    usleep(10000);
    HOLDS(told_file == pipes[0]);
    NUMBER("code", told_code);
}

static void a_size_past_4_gb(void)
{
    char *place = mmap(0, 4 * 4096, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    SHOW(syscall(SYS_mremap, place, 0xf0000000u, 4096, 0));
    place[3 * 4096] = 1;
    puts("still there");
}

/* The number of a segment, loaded from the memory of a thread, which lies through %gs. */
static __thread unsigned short number_of_own;

static void load_from_thread_memory(void)
{
    static unsigned words[2] = { 1234, 5678 };
    struct user_desc segment = { -1, (unsigned long)words, 0xfffff, 1, 0, 0, 1, 0, 1 };
    SHOW(syscall(SYS_set_thread_area, &segment));
    number_of_own = segment.entry_number * 8 + 3;
    unsigned first;
    asm volatile("mov %%gs:%1, %%fs\n mov %%fs:0, %0" : "=r"(first) : "m"(*(unsigned short *)
        ((char *)&number_of_own - (char *)__builtin_thread_pointer())));
    NUMBER("read through %fs", first);
}

static void one(const char *name, void (*it)(void))
{
    int status;
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        it();
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, &status, 0);
    printf("%s: ", name);
    if (WIFSIGNALED(status))
        printf("ended by %d\n", WTERMSIG(status));
    else
        printf("ended with %d\n", WEXITSTATUS(status));
}

int main(int count, char **arguments)
{
    if (count > 1) {
        NUMBER("went down", down(5000));
        return 0;
    }
    one("ignored while it comes", ignored_while_it_comes);
    one("default while it comes", default_while_it_comes);
    one("flags", flags_after_a_request);
    one("bad list", thread_with_a_bad_list_ends);
    one("who may look", anybody_may_look);
    one("large stack", a_large_stack);
    one("controls", controls_of_their_own);
    one("old locks", long_locks_the_old_way);
    one("ready file", told_which_file_is_ready);
    one("past 4 GB", a_size_past_4_gb);
    one("segment through %gs", load_from_thread_memory);
    return 0;
}
