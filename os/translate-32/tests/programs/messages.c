/* Messages with what travels beside them, at the edges: rooms that are too small or cannot be written,
   lists of which only a part goes, and more than anybody takes. */
#include "show.h"
#include <fcntl.h>
#include <sys/mman.h>
#include <sys/socket.h>
#include <sys/un.h>
#include <sys/wait.h>
#include <time.h>

#ifndef SO_PASSPIDFD
#define SO_PASSPIDFD 76
#endif

/* The lowest number that no open file has: what was opened and not told shows here. */
static int free_number(void)
{
    int number = dup(0);
    close(number);
    return number;
}

static void send_files(int to, const int *files, int count)
{
    union { char room[CMSG_SPACE(4 * sizeof(int))]; struct cmsghdr head; } control = { 0 };
    struct iovec piece = { "x", 1 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = control.room,
                              .msg_controllen = CMSG_SPACE(count * sizeof(int)) };
    control.head.cmsg_level = SOL_SOCKET;
    control.head.cmsg_type = SCM_RIGHTS;
    control.head.cmsg_len = CMSG_LEN(count * sizeof(int));
    memcpy(CMSG_DATA(&control.head), files, count * sizeof(int));
    SHOW(sendmsg(to, &message, 0));
}

static void receive_with(int from, void *room, size_t size)
{
    char byte;
    struct iovec piece = { &byte, 1 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = room, .msg_controllen = size };
    int before = free_number();
    SHOW(recvmsg(from, &message, 0));
    printf("  room %d, used %d, flags %x\n", (int)size, (int)message.msg_controllen, message.msg_flags);
    int told = 0;
    /* Only what could be written is read. */
    for (struct cmsghdr *head = message.msg_controllen ? CMSG_FIRSTHDR(&message) : 0; head;
         head = CMSG_NXTHDR(&message, head)) {
        int count = (head->cmsg_len - CMSG_LEN(0)) / sizeof(int);
        printf("  item %d %d %d\n", head->cmsg_level, head->cmsg_type, (int)head->cmsg_len);
        if (head->cmsg_type == SCM_CREDENTIALS)
            continue;
        for (int i = 0; i < count; i++, told++)
            close(((int *)CMSG_DATA(head))[i]);
    }
    printf("  told %d, numbers left open %d\n", told, free_number() - before);
}

/* Whether another program finds the file locked. */
static void locked(int file)
{
    int status = 0;
    pid_t child = fork();
    if (child == 0) {
        struct flock lock = { .l_type = F_WRLCK };
        fcntl(file, F_GETLK, &lock);
        _exit(lock.l_type == F_UNLCK ? 0 : 1);
    }
    waitpid(child, &status, 0);
    NUMBER("  still locked", WEXITSTATUS(status));
}

static void files(int with_credentials, int sender)
{
    int pair[2], on = 1, sent[3];
    union { char room[256]; struct cmsghdr head; } control;
    struct flock lock = { .l_type = F_WRLCK };
    socketpair(AF_UNIX, SOCK_DGRAM, 0, pair);
    if (with_credentials)
        SHOW(setsockopt(pair[1], SOL_SOCKET, SO_PASSCRED, &on, sizeof on));
    sent[0] = open("first", O_CREAT | O_RDWR, 0600);
    sent[1] = open("second", O_CREAT | O_RDWR, 0600);
    sent[2] = sent[1];
    SHOW(fcntl(sent[1], F_SETLK, &lock));
    const int rooms[] = { 0, 8, 12, 15, 16, 19, 20, 24, 40, 44, 48, 200 };
    for (unsigned i = 0; i < sizeof rooms / sizeof *rooms; i++) {
        send_files(pair[0], sent, 3);
        receive_with(pair[1], control.room, rooms[i]);
        locked(sent[1]);
    }
    /* A room that cannot be written: the message has come, its files are not opened. */
    void *closed = mmap(0, 4096, PROT_READ, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    send_files(pair[0], sent, 2);
    int before = free_number();
    char byte;
    struct iovec piece = { &byte, 1 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = closed, .msg_controllen = 64 };
    SHOW(recvmsg(pair[1], &message, 0));
    printf("  used %d, flags %x, numbers left open %d\n", (int)message.msg_controllen, message.msg_flags,
           free_number() - before);
    if (sender) {
        SHOW(setsockopt(pair[1], SOL_SOCKET, SO_PASSPIDFD, &on, sizeof on));
        for (int room = 12; room <= 16; room += 4) {
            send_files(pair[0], sent, 0);
            receive_with(pair[1], control.room, room);
        }
    }
    close(sent[0]);
    close(sent[1]);
    close(pair[0]);
    close(pair[1]);
}

static void too_much(void)
{
    int pair[2];
    size_t size = 2 << 20;
    char *room = calloc(1, size);
    struct iovec piece = { "x", 1 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = room };
    socketpair(AF_UNIX, SOCK_DGRAM, 0, pair);
    struct cmsghdr *head = (void *)room;
    const size_t sizes[] = { 200 << 10, 700 << 10, 2 << 20 };
    for (unsigned i = 0; i < 3; i++) {
        head->cmsg_level = 12345;
        head->cmsg_len = message.msg_controllen = sizes[i];
        SHOW(sendmsg(pair[0], &message, 0));
    }
    /* Many small items, each longer in the kernel's form. */
    for (size_t at = 0; at + 12 <= size; at += 12)
        *(struct cmsghdr *)(room + at) = (struct cmsghdr){ 12, 12345, 0 };
    message.msg_controllen = size / 12 * 12;
    SHOW(sendmsg(pair[0], &message, 0));
    free(room);
}

/* How many messages wait. */
static int waiting(int socket)
{
    int count = 0;
    char byte;
    while (recv(socket, &byte, 1, MSG_DONTWAIT) >= 0)
        count++;
    return count;
}

static void lists(void)
{
    int pair[2];
    socketpair(AF_UNIX, SOCK_DGRAM, 0, pair);
    char *pages = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    munmap(pages + 4096, 4096);
    char byte = 'y';
    struct iovec piece = { &byte, 1 };
    /* The second message's count of bytes lies beyond the end. */
    struct mmsghdr *list = (void *)(pages + 4096 - sizeof *list - sizeof(struct msghdr));
    list[0] = (struct mmsghdr){ { .msg_iov = &piece, .msg_iovlen = 1 } };
    list[1].msg_hdr = list[0].msg_hdr;
    SHOW(sendmmsg(pair[0], list, 2, 0));
    NUMBER("  waiting", waiting(pair[1]));
    send(pair[0], "a", 1, 0);
    send(pair[0], "b", 1, 0);
    SHOW(recvmmsg(pair[1], list, 2, MSG_DONTWAIT, 0));
    NUMBER("  waiting", waiting(pair[1]));

    /* Only one is there, and the time that is left is told. */
    struct mmsghdr two[2] = { list[0], list[0] };
    struct timespec limit = { 5, 0 };
    send(pair[0], "c", 1, 0);
    SHOW(recvmmsg(pair[1], two, 2, MSG_WAITFORONE, &limit));
    HOLDS(limit.tv_sec == 4);
    close(pair[0]);
    close(pair[1]);

    /* Of a stream only a part goes: nothing is sent after it. */
    static char large[1 << 20];
    struct iovec whole = { large, sizeof large };
    int small = 1 << 14;
    socketpair(AF_UNIX, SOCK_STREAM | SOCK_NONBLOCK, 0, pair);
    setsockopt(pair[0], SOL_SOCKET, SO_SNDBUF, &small, sizeof small);
    two[0] = two[1] = (struct mmsghdr){ { .msg_iov = &whole, .msg_iovlen = 1 } };
    SHOW(sendmmsg(pair[0], two, 2, 0));
    HOLDS(two[0].msg_len > 0 && two[0].msg_len < sizeof large);
    HOLDS(two[1].msg_len == 0);
}

int main(void)
{
    files(0, 0);
    files(1, 0);
    files(0, 1);
    too_much();
    lists();
    return 0;
}
