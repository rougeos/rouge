/* Shared memory, semaphores and queues of messages, by both ways in. */
#include "show.h"
#include <fcntl.h>
#include <mqueue.h>
#include <signal.h>
#include <sys/ipc.h>
#include <sys/msg.h>
#include <sys/sem.h>
#include <sys/shm.h>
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
    posix();
    return 0;
}
