/* Sockets: messages, what travels beside them, and options. */
#include "show.h"
#include <sys/wait.h>
#include <sched.h>
#include <arpa/inet.h>
#include <fcntl.h>
#include <linux/filter.h>
#include <linux/sockios.h>
#include <net/if.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/uio.h>
#include <sys/un.h>
#include <time.h>

/* The older way to all of them: one request, and the values in memory. */
static long older(int call, long a, long b, long c, long d, long e, long f)
{
    long values[6] = { a, b, c, d, e, f };
    return syscall(SYS_socketcall, call, values);
}

static void show_items(struct msghdr *message)
{
    for (struct cmsghdr *item = CMSG_FIRSTHDR(message); item; item = CMSG_NXTHDR(message, item)) {
        int size = item->cmsg_len - CMSG_LEN(0);
        printf("item %d/%d, %d bytes", item->cmsg_level, item->cmsg_type, size);
        if (item->cmsg_level == SOL_SOCKET && item->cmsg_type == SCM_RIGHTS) {
            int *files = (int *)CMSG_DATA(item);
            for (int i = 0; i < size / 4; i++) {
                printf(" file %s", fcntl(files[i], F_GETFD) >= 0 ? "open" : "NOT OPEN");
                close(files[i]);
            }
        }
        if (item->cmsg_level == SOL_SOCKET && item->cmsg_type == SCM_CREDENTIALS)
            printf(" from us %d", ((struct ucred *)CMSG_DATA(item))->pid == getpid());
        if (item->cmsg_level == SOL_SOCKET && (item->cmsg_type == SO_TIMESTAMP || item->cmsg_type == SO_TIMESTAMPNS)) {
            struct timeval *time = (void *)CMSG_DATA(item);
            printf(" lately %d", time->tv_sec > 1600000000 && time->tv_usec >= 0);
        }
        if (item->cmsg_level == IPPROTO_IP && item->cmsg_type == IP_PKTINFO)
            printf(" to %s", inet_ntoa(((struct in_pktinfo *)CMSG_DATA(item))->ipi_addr));
        printf("\n");
    }
    printf("flags %x, room used %d\n", message->msg_flags, (int)message->msg_controllen);
}

static int lowest_free(void)
{
    int file = dup(0);
    close(file);
    return file;
}

/* Sends so many open files, and receives them with so much room. */
static void files(int count, int room, int with_name)
{
    int pair[2], *files;
    char text[4] = "abc", space[4096] = "", read[8] = "";
    struct iovec piece = { text, 3 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = space, .msg_controllen = CMSG_SPACE(4 * count) };
    struct cmsghdr *item = CMSG_FIRSTHDR(&message);

    socketpair(AF_UNIX, SOCK_DGRAM, 0, pair);
    int one = 1;
    if (with_name) setsockopt(pair[1], SOL_SOCKET, SO_PASSCRED, &one, sizeof one);
    item->cmsg_level = SOL_SOCKET, item->cmsg_type = SCM_RIGHTS, item->cmsg_len = CMSG_LEN(4 * count);
    files = (int *)CMSG_DATA(item);
    for (int i = 0; i < count; i++) files[i] = 0;
    SHOW(sendmsg(pair[0], &message, 0));
    int before = lowest_free();
    memset(space, 0, sizeof space);
    piece = (struct iovec){ read, 8 };
    message.msg_controllen = room;
    message.msg_flags = 0;
    SHOW(recvmsg(pair[1], &message, MSG_CMSG_CLOEXEC));
    show_items(&message);
    HOLDS(lowest_free() == before);
    close(pair[0]);
    close(pair[1]);
}

static void beside(void)
{
    files(1, 64, 0);
    files(3, 64, 0);
    files(3, CMSG_LEN(8), 0);
    files(3, CMSG_LEN(6), 0);
    files(2, CMSG_LEN(0), 0);
    files(2, 5, 0);
    files(2, 0, 0);
    files(2, 200, 1);
    files(2, CMSG_SPACE(12) + CMSG_LEN(4), 1);
    files(250, 4096, 0);

    int pair[2];
    char text[4] = "abc", bad[16] = "";
    struct iovec piece = { text, 3 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1, .msg_control = bad, .msg_controllen = 16 };
    socketpair(AF_UNIX, SOCK_STREAM, 0, pair);
    *(int *)bad = 5;
    SHOW(sendmsg(pair[0], &message, 0));
    *(int *)bad = 500;
    SHOW(sendmsg(pair[0], &message, 0));
    message.msg_controllen = 3;
    SHOW(sendmsg(pair[0], &message, 0));
    message.msg_control = (void *)8, message.msg_controllen = 16;
    SHOW(sendmsg(pair[0], &message, 0));
    SHOW(sendmsg(pair[0], (void *)8, 0));
    message.msg_iovlen = 2000;
    SHOW(sendmsg(pair[0], &message, 0));
    struct stat stat;
    HOLDS(!fstat(pair[0], &stat) && S_ISSOCK(stat.st_mode));
}

static void datagrams(void)
{
    struct sockaddr_in here = { .sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK) }, from;
    socklen_t length = sizeof here;
    int a = socket(AF_INET, SOCK_DGRAM, 0), b = socket(AF_INET, SOCK_DGRAM, 0), one = 1;
    char text[3][16], names[256];
    memset(text, 0, sizeof text);

    SHOW(bind(a, (void *)&here, sizeof here));
    SHOW(getsockname(a, (void *)&here, &length));
    HOLDS(here.sin_port != 0);
    SHOW(setsockopt(a, SOL_SOCKET, SO_TIMESTAMP, &one, sizeof one));
    SHOW(setsockopt(a, IPPROTO_IP, IP_PKTINFO, &one, sizeof one));
    SHOW(sendto(b, "hello", 5, 0, (void *)&here, sizeof here));
    struct iovec piece = { text[0], 16 };
    struct msghdr message = { .msg_name = &from, .msg_namelen = sizeof from, .msg_iov = &piece, .msg_iovlen = 1, .msg_control = names, .msg_controllen = sizeof names };
    SHOW(recvmsg(a, &message, 0));
    printf("%s from %s, %d\n", text[0], inet_ntoa(from.sin_addr), message.msg_namelen);
    show_items(&message);
    one = 0;
    setsockopt(a, SOL_SOCKET, SO_TIMESTAMP, &one, sizeof one);
    one = 1;
    SHOW(setsockopt(a, SOL_SOCKET, SO_TIMESTAMPNS, &one, sizeof one));
    sendto(b, "again", 5, 0, (void *)&here, sizeof here);
    message.msg_controllen = sizeof names;
    SHOW(recvmsg(a, &message, 0));
    show_items(&message);
    one = 0;
    setsockopt(a, SOL_SOCKET, SO_TIMESTAMPNS, &one, sizeof one);

    SHOW(connect(b, (void *)&here, sizeof here));
    struct iovec out[3] = { { "one", 3 }, { "three", 5 }, { "seven77", 7 } }, in[3] = { { text[0], 16 }, { text[1], 16 }, { text[2], 16 } };
    struct mmsghdr several[3];
    memset(several, 0, sizeof several);
    for (int i = 0; i < 3; i++) several[i].msg_hdr.msg_iov = out + i, several[i].msg_hdr.msg_iovlen = 1;
    SHOW(sendmmsg(b, several, 3, 0));
    printf("%d %d %d\n", several[0].msg_len, several[1].msg_len, several[2].msg_len);
    for (int i = 0; i < 3; i++) several[i].msg_hdr.msg_iov = in + i;
    struct timespec limit = { 1, 0 };
    SHOW(recvmmsg(a, several, 3, 0, &limit));
    HOLDS(limit.tv_sec == 0 && limit.tv_nsec > 0);
    printf("%.*s %.*s %.*s\n", several[0].msg_len, text[0], several[1].msg_len, text[1], several[2].msg_len, text[2]);
    SHOW(recvmmsg(a, several, 3, MSG_DONTWAIT, 0));
    for (int i = 0; i < 2; i++) send(b, "x", 1, 0);
    SHOW(recvmmsg(a, several, 3, MSG_WAITFORONE, 0));
    limit = (struct timespec){ -1, 0 };
    SHOW(recvmmsg(a, several, 3, 0, &limit));

    struct timeval wait = { 0, 20000 };
    SHOW(setsockopt(a, SOL_SOCKET, SO_RCVTIMEO, &wait, sizeof wait));
    wait = (struct timeval){ 9, 9 };
    length = sizeof wait;
    SHOW(getsockopt(a, SOL_SOCKET, SO_RCVTIMEO, &wait, &length));
    printf("%ld.%06ld %d\n", (long)wait.tv_sec, (long)wait.tv_usec, length);
    SHOW(recv(a, text, 1, 0));
    SHOW(setsockopt(a, SOL_SOCKET, SO_RCVTIMEO, &wait, 4));
    struct { long long seconds, microseconds; } later = { 3, 4 };
    SHOW(setsockopt(a, SOL_SOCKET, 66, &later, sizeof later));
    SHOW(getsockopt(a, SOL_SOCKET, SO_RCVTIMEO, &wait, &length));
    printf("%ld\n", (long)wait.tv_sec);

    /* A filter that lets one byte through of each message. */
    struct sock_filter steps[] = { BPF_STMT(BPF_RET | BPF_K, 9) };
    struct sock_fprog filter = { 1, steps };
    SHOW(setsockopt(a, SOL_SOCKET, SO_ATTACH_FILTER, &filter, sizeof filter));
    send(b, "cut off", 7, 0);
    SHOW(recv(a, text, 16, MSG_TRUNC));
    SHOW(setsockopt(a, SOL_SOCKET, SO_ATTACH_FILTER, &filter, 4));
    SHOW(setsockopt(a, SOL_SOCKET, SO_DETACH_FILTER, &one, sizeof one));

    struct timeval came;
    SHOW(ioctl(a, SIOCGSTAMP, &came));
    HOLDS(came.tv_sec > 1600000000);
    struct timespec came_finer;
    SHOW(ioctl(a, 0x8907, &came_finer));
    HOLDS(came_finer.tv_sec > 1600000000);
    send(b, "12345", 5, 0);
    SHOW(ioctl(a, FIONREAD, &one));
    NUMBER("waits", one);

    struct group_req group = { 0 };
    ((struct sockaddr_in *)&group.gr_group)->sin_family = AF_INET;
    ((struct sockaddr_in *)&group.gr_group)->sin_addr.s_addr = inet_addr("239.1.2.3");
    group.gr_interface = if_nametoindex("lo");
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_JOIN_GROUP, &group, sizeof group));
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_JOIN_GROUP, &group, sizeof group));
    struct group_source_req sender = { .gsr_interface = group.gr_interface, .gsr_group = group.gr_group, .gsr_source = group.gr_group };
    ((struct sockaddr_in *)&sender.gsr_source)->sin_addr.s_addr = inet_addr("127.0.0.9");
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_BLOCK_SOURCE, &sender, sizeof sender));
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_UNBLOCK_SOURCE, &sender, sizeof sender));
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_LEAVE_GROUP, &group, sizeof group));
    SHOW(setsockopt(a, IPPROTO_IP, MCAST_LEAVE_GROUP, &group, 8));
    close(a);
    close(b);
}

/* Several items beside one message, sent and received, and with too little room for the second. */
static void several_items(void)
{
    struct sockaddr_in6 here = { .sin6_family = AF_INET6, .sin6_addr = IN6ADDR_LOOPBACK_INIT };
    socklen_t length = sizeof here;
    int a = socket(AF_INET6, SOCK_DGRAM, 0), b = socket(AF_INET6, SOCK_DGRAM, 0), one = 1;
    char text[16];
    union { char bytes[256]; struct cmsghdr head; } items;
    SHOW(bind(a, (void *)&here, sizeof here));
    SHOW(getsockname(a, (void *)&here, &length));
    SHOW(setsockopt(a, IPPROTO_IPV6, IPV6_RECVTCLASS, &one, sizeof one));
    SHOW(setsockopt(a, IPPROTO_IPV6, IPV6_RECVHOPLIMIT, &one, sizeof one));
    SHOW(setsockopt(a, IPPROTO_IPV6, IPV6_RECVPKTINFO, &one, sizeof one));

    memset(&items, 0, sizeof items);
    struct iovec piece = { "both", 4 };
    struct msghdr message = { .msg_name = &here, .msg_namelen = sizeof here, .msg_iov = &piece, .msg_iovlen = 1, .msg_control = &items, .msg_controllen = 2 * CMSG_SPACE(sizeof(int)) };
    struct cmsghdr *item = CMSG_FIRSTHDR(&message);
    *item = (struct cmsghdr){ CMSG_LEN(sizeof(int)), IPPROTO_IPV6, IPV6_TCLASS };
    *(int *)CMSG_DATA(item) = 0x20;
    item = CMSG_NXTHDR(&message, item);
    *item = (struct cmsghdr){ CMSG_LEN(sizeof(int)), IPPROTO_IPV6, IPV6_HOPLIMIT };
    *(int *)CMSG_DATA(item) = 7;
    int rooms[] = { sizeof items, 2 * CMSG_SPACE(sizeof(int)) + CMSG_SPACE(sizeof(struct in6_pktinfo)), 60, 50, 36, 32, 30, 20, 16, 13, 12, 5, 0 };
    for (unsigned i = 0; i < sizeof rooms / sizeof *rooms; i++) {
        SHOW(sendmsg(b, &message, 0));
        union { char bytes[256]; struct cmsghdr head; } came;
        memset(&came, 0, sizeof came);
        struct iovec into = { text, sizeof text };
        struct msghdr received = { .msg_iov = &into, .msg_iovlen = 1, .msg_control = &came, .msg_controllen = rooms[i] };
        NUMBER("room", rooms[i]);
        SHOW(recvmsg(a, &received, 0));
        show_items(&received);
        for (item = CMSG_FIRSTHDR(&received); item; item = CMSG_NXTHDR(&received, item))
            if (item->cmsg_type != IPV6_PKTINFO && item->cmsg_len == CMSG_LEN(sizeof(int))) NUMBER("value", *(int *)CMSG_DATA(item));
    }
    /* The first is one byte too long: then the second does not start where it seems to. */
    CMSG_FIRSTHDR(&message)->cmsg_len++;
    SHOW(sendmsg(b, &message, 0));
    close(a);
    close(b);
}

static void streams(void)
{
    struct sockaddr_in here = { .sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK) };
    socklen_t length = sizeof here;
    int a = socket(AF_INET, SOCK_STREAM, 0), b = socket(AF_INET, SOCK_STREAM, 0), one = 1;
    char text[16] = "";
    SHOW(setsockopt(a, SOL_SOCKET, SO_REUSEADDR, &one, sizeof one));
    SHOW(bind(a, (void *)&here, sizeof here));
    SHOW(listen(a, 5));
    getsockname(a, (void *)&here, &length);
    SHOW(connect(b, (void *)&here, sizeof here));
    WORKS(one = accept4(a, 0, 0, SOCK_CLOEXEC));
    SHOW(send(b, "text", 4, MSG_NOSIGNAL));
    SHOW(recv(one, text, 16, 0));
    puts(text);
    struct tcp_info info;
    length = sizeof info;
    SHOW(getsockopt(b, IPPROTO_TCP, TCP_INFO, &info, &length));
    NUMBER("state", info.tcpi_state);
    SHOW(shutdown(b, SHUT_WR));
    SHOW(recv(one, text, 16, 0));
    close(one);
    close(a);
    close(b);
    struct sockaddr_un name = { .sun_family = AF_UNIX, .sun_path = "\0nobody listens here" };
    a = socket(AF_UNIX, SOCK_STREAM, 0);
    SHOW(connect(a, (void *)&name, sizeof name));
    SHOW(getpeername(a, (void *)&name, &length));
    SHOW(getsockopt(a, SOL_SOCKET, SO_TYPE, &one, (void *)8));
    close(a);
}

static void the_older_way(void)
{
    int pair[2], file;
    char text[16] = "";
    struct iovec piece = { text, 16 };
    struct msghdr message = { .msg_iov = &piece, .msg_iovlen = 1 };
    struct sockaddr_in here = { .sin_family = AF_INET, .sin_addr.s_addr = htonl(INADDR_LOOPBACK) };
    socklen_t length = sizeof here;
    WORKS(file = older(1, AF_INET, SOCK_STREAM, 0, 0, 0, 0));
    SHOW(older(2, file, (long)&here, sizeof here, 0, 0, 0));
    SHOW(older(4, file, 1, 0, 0, 0, 0));
    SHOW(older(6, file, (long)&here, (long)&length, 0, 0, 0));
    SHOW(older(3, 99, (long)&here, sizeof here, 0, 0, 0));
    SHOW(older(7, file, (long)&here, (long)&length, 0, 0, 0));
    fcntl(file, F_SETFL, O_NONBLOCK);
    SHOW(older(5, file, 0, 0, 0, 0, 0));
    SHOW(older(18, file, 0, 0, 0, 0, 0));
    close(file);
    SHOW(older(8, AF_UNIX, SOCK_DGRAM, 0, (long)pair, 0, 0));
    SHOW(older(9, pair[0], (long)"nine", 4, 0, 0, 0));
    SHOW(older(10, pair[1], (long)text, 16, 0, 0, 0));
    SHOW(older(11, pair[0], (long)"eleven", 6, 0, 0, 0));
    SHOW(older(12, pair[1], (long)text, 16, 0, 0, 0));
    puts(text);
    SHOW(older(16, pair[0], (long)&message, 0, 0, 0, 0));
    SHOW(older(17, pair[1], (long)&message, 0, 0, 0, 0));
    struct timeval wait = { 5, 0 };
    length = sizeof wait;
    SHOW(older(14, pair[0], SOL_SOCKET, SO_SNDTIMEO, (long)&wait, sizeof wait, 0));
    SHOW(older(15, pair[0], SOL_SOCKET, SO_SNDTIMEO, (long)&wait, (long)&length, 0));
    printf("%ld %d\n", (long)wait.tv_sec, length);
    SHOW(older(13, pair[0], SHUT_RDWR, 0, 0, 0, 0));
    SHOW(older(0, 0, 0, 0, 0, 0, 0));
    SHOW(older(21, 0, 0, 0, 0, 0, 0));
    SHOW(syscall(SYS_socketcall, 1, 8));
    close(pair[0]);
    close(pair[1]);
}

static void interfaces(void)
{
    int file = socket(AF_INET, SOCK_DGRAM, 0);
    struct ifreq one = { .ifr_name = "lo" }, all[8];
    struct ifconf list = { .ifc_len = 0, .ifc_req = 0 };
    SHOW(ioctl(file, SIOCGIFCONF, &list));
    HOLDS(list.ifc_len >= (int)sizeof *all);
    list = (struct ifconf){ .ifc_len = sizeof all, .ifc_req = all };
    SHOW(ioctl(file, SIOCGIFCONF, &list));
    printf("%s %s\n", all[0].ifr_name, inet_ntoa(((struct sockaddr_in *)&all[0].ifr_addr)->sin_addr));
    SHOW(ioctl(file, SIOCGIFFLAGS, &one));
    printf("%x\n", one.ifr_flags);
    SHOW(ioctl(file, SIOCGIFMTU, &one));
    NUMBER("size", one.ifr_mtu);
    SHOW(ioctl(file, SIOCGIFNETMASK, &one));
    puts(inet_ntoa(((struct sockaddr_in *)&one.ifr_addr)->sin_addr));
    SHOW(ioctl(file, SIOCGIFINDEX, &one));
    SHOW(ioctl(file, SIOCGIFNAME, &one));
    puts(one.ifr_name);
    strcpy(one.ifr_name, "nothing");
    SHOW(ioctl(file, SIOCGIFFLAGS, &one));
    struct { unsigned command, value; } link = { 0xa, 77 };
    strcpy(one.ifr_name, "lo");
    one.ifr_data = (void *)&link;
    SHOW(ioctl(file, SIOCETHTOOL, &one));
    NUMBER("connected", link.value);
    close(file);
}

/* A network of its own with more addresses than 64. */
static void many_addresses(void)
{
    static struct ifreq all[100];
    fflush(stdout);
    pid_t child = fork();
    if (!child) {
        if (unshare(CLONE_NEWNET) && unshare(CLONE_NEWUSER | CLONE_NEWNET)) {
            puts("no network of our own");
            fflush(stdout);
            _exit(0);
        }
        int file = socket(AF_INET, SOCK_DGRAM, 0), set = 0;
        struct ifreq one = { .ifr_name = "lo" };
        one.ifr_flags = IFF_UP | IFF_LOOPBACK;
        SHOW(ioctl(file, SIOCSIFFLAGS, &one));
        for (int i = 1; i <= 80; i++) {
            struct sockaddr_in *address = (void *)&one.ifr_addr;
            snprintf(one.ifr_name, sizeof one.ifr_name, "lo:%d", i);
            *address = (struct sockaddr_in){ .sin_family = AF_INET, .sin_addr.s_addr = htonl(0x0a000000 + i) };
            set += !ioctl(file, SIOCSIFADDR, &one);
        }
        NUMBER("set", set);
        struct ifconf list = { .ifc_len = 0, .ifc_req = 0 };
        SHOW(ioctl(file, SIOCGIFCONF, &list));
        NUMBER("needs", list.ifc_len);
        list = (struct ifconf){ .ifc_len = sizeof all, .ifc_req = all };
        SHOW(ioctl(file, SIOCGIFCONF, &list));
        NUMBER("told", list.ifc_len);
        puts(all[list.ifc_len / sizeof *all - 1].ifr_name);
        list = (struct ifconf){ .ifc_len = 70 * sizeof *all, .ifc_req = all };
        SHOW(ioctl(file, SIOCGIFCONF, &list));
        NUMBER("told", list.ifc_len);
        list = (struct ifconf){ .ifc_len = 0x7fffffff, .ifc_req = all };
        SHOW(ioctl(file, SIOCGIFCONF, &list));
        NUMBER("told", list.ifc_len);
        fflush(stdout);
        _exit(0);
    }
    waitpid(child, 0, 0);
}

int main(void)
{
    beside();
    datagrams();
    several_items();
    streams();
    the_older_way();
    interfaces();
    many_addresses();
    return 0;
}
