/* Shared memory, semaphores and queues of messages, by both ways in. */
#include "show.h"
#include <fcntl.h>
#include <mqueue.h>
#include <sched.h>
#include <signal.h>
#include <sys/ipc.h>
#include <sys/mman.h>
#include <sys/msg.h>
#include <sys/resource.h>
#include <sys/sem.h>
#include <sys/shm.h>
#include <sys/wait.h>
#include <time.h>

union semun { int val; struct semid_ds *buf; unsigned short *array; struct seminfo *info; };

static long older(int call, long a, long b, long c, void *place, long e)
{
    return syscall(SYS_ipc, call, a, b, c, place, e);
}

static void semaphores(void)
{
    int id = semget(IPC_PRIVATE, 3, IPC_CREAT | 0640);
    struct semid_ds about;
    unsigned short values[3] = { 5, 6, 7 };
    struct sembuf up = { 1, 2, 0 }, down = { 0, -1, IPC_NOWAIT }, wait = { 2, -100, 0 };
    struct timespec soon = { 0, 2000000 };
    struct seminfo limits;
    HOLDS(id >= 0);
    SHOW(semctl(id, 0, SETALL, (union semun){ .array = values }));
    SHOW(semop(id, &up, 1));
    SHOW(semop(id, &down, 1));
    memset(values, 0, sizeof values);
    SHOW(semctl(id, 0, GETALL, (union semun){ .array = values }));
    printf("%d %d %d\n", values[0], values[1], values[2]);
    SHOW(semctl(id, 0, SETVAL, (union semun){ .val = 0 }));
    SHOW(semop(id, &down, 1));
    SHOW(semtimedop(id, &wait, 1, &soon));
    SHOW(semctl(id, 1, GETVAL));
    SHOW(semctl(id, 0, IPC_STAT, (union semun){ .buf = &about }));
    printf("%d %o\n", (int)about.sem_nsems, about.sem_perm.mode);
    HOLDS(about.sem_ctime > 1600000000 && about.sem_perm.uid == getuid());
    about.sem_perm.mode = 0600;
    SHOW(semctl(id, 0, IPC_SET, (union semun){ .buf = &about }));
    semctl(id, 0, IPC_STAT, (union semun){ .buf = &about });
    printf("%o\n", about.sem_perm.mode);
    SHOW(semctl(id, 0, IPC_INFO, (union semun){ .info = &limits }) >= 0);
    NUMBER("most", limits.semmsl);
    SHOW(older(1, id, 1, 0, &up, 0));
    SHOW(older(4, id, 1, 0, &wait, (long)&soon));
    union semun value = { .val = 9 };
    SHOW(older(3, id, 1, SETVAL, &value, 0));
    SHOW(older(3, id, 1, GETVAL, &value, 0));
    SHOW(semctl(id, 0, IPC_RMID));
    SHOW(semctl(id, 0, IPC_RMID));
}

static void messages(void)
{
    int id = msgget(IPC_PRIVATE, IPC_CREAT | 0600);
    static struct { long kind; char text[9000]; } message = { 5, "five" }, got;
    struct msqid_ds about;
    HOLDS(id >= 0);
    SHOW(msgsnd(id, &message, 4, 0));
    message.kind = 6;
    memset(message.text, 'x', 8001);
    SHOW(msgsnd(id, &message, 8001, 0));
    SHOW(msgctl(id, IPC_STAT, &about));
    printf("%d %d %d\n", (int)about.msg_qnum, (int)about.msg_cbytes, about.msg_lspid == getpid());
    SHOW(msgrcv(id, &got, 9000, 6, 0));
    printf("%ld %d\n", got.kind, memcmp(got.text, message.text, 8001));
    SHOW(msgrcv(id, &got, 2, 0, 0));
    SHOW(msgrcv(id, &got, 2, 0, MSG_NOERROR));
    printf("%ld %.2s\n", got.kind, got.text);
    SHOW(msgrcv(id, &got, 2, 0, IPC_NOWAIT));
    message.kind = 0;
    SHOW(msgsnd(id, &message, 4, 0));
    message.kind = 7;
    SHOW(msgsnd(id, &message, -1, 0));
    SHOW(msgsnd(id, &message, 100000, 0));
    SHOW(msgsnd(id, &message, 0, 0));
    SHOW(msgrcv(id, &got, 0, -8, 0));
    about.msg_qbytes = 1000;
    SHOW(msgctl(id, IPC_SET, &about));
    msgctl(id, IPC_STAT, &about);
    NUMBER("room", about.msg_qbytes);
    SHOW(older(11, id, 4, 0, &message, 0));
    struct { void *place; long kind; } both = { &got, 0 };
    SHOW(older(12, id, 9, 0, &both, 0));
    SHOW(older(11, id, 3, 0, &message, 0));
    SHOW(older(0x1000c, id, 9, 0, &got, 7));
    SHOW(older(14, id, IPC_RMID, 0, 0, 0));
    SHOW(msgget(1234567, 0));
}

static void memory(void)
{
    int id = shmget(IPC_PRIVATE, 10000, IPC_CREAT | 0600);
    struct shmid_ds about;
    struct shminfo limits;
    struct shm_info use;
    unsigned address = 0;
    HOLDS(id >= 0);
    SHOW(older(21, id, 0, (long)&address, 0, 0));
    strcpy((char *)address, "text");
    char *again = shmat(id, 0, 0);
    puts(again);
    SHOW(older(24, id, IPC_STAT | 0x100, 0, &about, 0));
    printf("%d %d\n", (int)about.shm_segsz, (int)about.shm_nattch);
    about.shm_perm.mode = 0640;
    SHOW(shmctl(id, IPC_SET, &about));
    shmctl(id, IPC_STAT, &about);
    printf("%o\n", about.shm_perm.mode);
    SHOW(shmctl(0, IPC_INFO, (void *)&limits) >= 0);
    printf("%lx %lx %ld\n", (long)limits.shmmax, (long)limits.shmall, (long)limits.shmmni);
    SHOW(shmctl(0, SHM_INFO, (void *)&use) >= 0);
    HOLDS(use.used_ids > 0 && use.shm_tot >= 3);
    SHOW(older(22, 0, 0, 0, (void *)address, 0));
    SHOW(shmdt(again));
    SHOW(older(23, IPC_PRIVATE, 0, IPC_CREAT, 0, 0));
    SHOW(older(24, id, IPC_RMID, 0, 0, 0));
    SHOW((long)shmat(id, 0, 0));
    SHOW(older(99, 0, 0, 0, 0, 0));
}

/* Nothing was written from `from` bytes on. */
static int untouched(const unsigned char *room, int from)
{
    for (int i = from; i < 128; i++)
        if (room[i] != 0x55)
            return 0;
    return 1;
}

/* The first form of `ipc`, without the flag that asks for the later structures (IPC_64): they are shorter.
   What the translator does not translate of them it refuses, so of those only what they leave is shown. */
static void first_forms(void)
{
    static const struct { int call, command, size; const char *what; } statuses[] = {
        { 24, 13, 48, "shared memory by index" }, { 24, 15, 48, "shared memory by any index" },
        { 14, 11, 56, "queue by index" }, { 14, 13, 56, "queue by any index" },
        { 3, 18, 44, "semaphores by index" }, { 3, 20, 44, "semaphores by any index" },
    };
    unsigned char room[128];
    int memory = shmget(IPC_PRIVATE, 4096, IPC_CREAT | 0600), queue = msgget(IPC_PRIVATE, IPC_CREAT | 0600);
    int set = semget(IPC_PRIVATE, 1, IPC_CREAT | 0600);
    memset(room, 0x55, sizeof room);
    SHOW(older(24, 0, 3 /* IPC_INFO */, 0, room, 0) >= 0);
    for (int i = 0; i < 5; i++)
        printf("%x ", ((unsigned *)room)[i]);
    printf("\nnothing after the five limits: %s\n", untouched(room, 20) ? "yes" : "NO");
    for (int i = 0; i < 6; i++) {
        int id = statuses[i].call == 24 ? memory : statuses[i].call == 14 ? queue : set;
        void *place = room;
        memset(room, 0x55, sizeof room);
        if (statuses[i].call == 3)
            older(3, id & 0x7fff, 0, statuses[i].command, &place, 0);
        else
            older(statuses[i].call, id & 0x7fff, statuses[i].command, 0, room, 0);
        printf("%s, nothing past the first form: %s\n", statuses[i].what, untouched(room, statuses[i].size) ? "yes" : "NO");
    }
    shmctl(memory, IPC_RMID, 0);
    msgctl(queue, IPC_RMID, 0);
    semctl(set, 0, IPC_RMID);
}

/* Messages whose text ends where the memory does, and sizes far above what a queue takes. */
static void queue_edges(void)
{
    int id = msgget(IPC_PRIVATE, IPC_CREAT | 0600);
    char *pages = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    unsigned *half = (unsigned *)(pages + 4096 - 8);
    static struct { long kind; char text[9000]; } message = { 1, "text" }, got;
    mprotect(pages + 4096, 4096, PROT_NONE);
    half[0] = 1, half[1] = 0x80000000;
    SHOW(syscall(SYS_msgsnd, id, half, 8, 0));
    half[0] = 0;
    SHOW(syscall(SYS_msgsnd, id, half, 8, 0));
    half[0] = 1;
    SHOW(syscall(SYS_msgsnd, id, half, 100000, 0));
    SHOW(syscall(SYS_msgsnd, -1, half, 8, 0));
    SHOW(syscall(SYS_msgsnd, 0x7fff0000, half, 8, 0));
    SHOW(syscall(SYS_msgsnd, id, half, 0x7ffffff0, 0));
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        struct rlimit most = { 1u << 30, 1u << 30 };
        SHOW(setrlimit(RLIMIT_AS, &most));
        SHOW(msgsnd(id, &message, 4, 0));
        SHOW(msgrcv(id, &got, 0x7ffffff0, 0, IPC_NOWAIT));
        printf("%.4s\n", got.text);
        SHOW(msgrcv(id, &got, 0x7ffffff0, 0, IPC_NOWAIT));
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, 0, 0);
    msgctl(id, IPC_RMID, 0);
    /* The largest size lowered after a message was sent: it is still received whole. */
    fflush(stdout);
    child = fork();
    if (!child) {
        if (unshare(CLONE_NEWIPC)) { puts("no queues of our own"); fflush(stdout); _exit(0); }
        id = msgget(IPC_PRIVATE, IPC_CREAT | 0600);
        memset(message.text, 'y', 8000);
        SHOW(msgsnd(id, &message, 8000, 0));
        FILE *largest = fopen("/proc/sys/kernel/msgmax", "w");
        HOLDS(largest && fputs("4096", largest) >= 0 && !fclose(largest));
        SHOW(msgrcv(id, &got, 9000, 0, IPC_NOWAIT));
        HOLDS(!memcmp(got.text, message.text, 8000));
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, 0, 0);
}

static void posix(void)
{
    struct mq_attr how = { .mq_maxmsg = 4, .mq_msgsize = 100 }, now;
    char text[100] = "";
    unsigned urgency = 0;
    struct timespec past = { 5, 0 };
    mq_unlink("/rouge-test");
    mqd_t queue = mq_open("/rouge-test", O_RDWR | O_CREAT | O_EXCL, 0600, &how);
    if (queue == (mqd_t)-1) {
        printf("queue: %s\n", strerrorname_np(errno));
        return;
    }
    SHOW(mq_getattr(queue, &now));
    printf("%ld %ld %ld\n", (long)now.mq_maxmsg, (long)now.mq_msgsize, (long)now.mq_curmsgs);
    struct sigevent notice = { .sigev_notify = SIGEV_SIGNAL, .sigev_signo = SIGUSR1, .sigev_value.sival_int = 77 };
    sigset_t set;
    siginfo_t info;
    sigemptyset(&set);
    sigaddset(&set, SIGUSR1);
    sigprocmask(SIG_BLOCK, &set, 0);
    SHOW(mq_notify(queue, &notice));
    SHOW(mq_send(queue, "less", 4, 1));
    SHOW(sigwaitinfo(&set, &info));
    printf("%d %d\n", info.si_code, info.si_value.sival_int);
    SHOW(mq_send(queue, "more", 4, 9));
    SHOW(mq_receive(queue, text, 100, &urgency));
    printf("%s %u\n", text, urgency);
    SHOW(mq_receive(queue, text, 100, 0));
    SHOW(mq_timedreceive(queue, text, 100, 0, &past));
    how.mq_flags = O_NONBLOCK;
    SHOW(mq_setattr(queue, &how, &now));
    SHOW(mq_receive(queue, text, 100, 0));
    SHOW(mq_receive(queue, text, 10, 0));
    SHOW(mq_close(queue));
    SHOW(mq_unlink("/rouge-test"));
}

int main(void)
{
    semaphores();
    messages();
    memory();
    first_forms();
    queue_edges();
    posix();
    return 0;
}
