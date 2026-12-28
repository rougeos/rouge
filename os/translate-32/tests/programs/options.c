/* Every option of the usual kinds of sockets by its number: read, set to one, and read again. So an option
   that the translator treats otherwise than the kernel is found without anybody knowing its name. */
#include "show.h"
#include <netinet/in.h>
#include <sys/socket.h>

/* Those that the translator refuses, by the kernel's numbers (src/requests/sockets.rs). */
static const char *refused(int level, int option)
{
    int is_internet = level == IPPROTO_IP || level == IPPROTO_IPV6;
    if (is_internet && (option == 64 || option == 65)) return "tables of the packet filter";
    if (level == IPPROTO_IP && option >= 128 && option <= 131) return "tables of the packet filter";
    if (is_internet && option == 48) return "a list of senders";
    if (is_internet && option >= 42 && option <= 47) return "groups cannot be read; sockets.c joins them";
    if (level == IPPROTO_IP && option == 9) return "what travels beside a message, as an option";
    if (level == IPPROTO_IPV6 && option == 6) return "what travels beside a message, as an option";
    if (level == IPPROTO_IP && (option == 16 || option == 17)) return "encrypted networks";
    if (level == IPPROTO_IPV6 && (option == 34 || option == 35)) return "encrypted networks";
    if (level == IPPROTO_TCP && option == 35) return "receiving without a copy";
    return 0;
}

/* Their value differs from run to run, or from one processor to the next. */
static int is_never_the_same(int level, int option)
{
    if (level == SOL_SOCKET) return option == 49 || option == 55 || option == 56 || option == 57 || option == 71;
    return level == IPPROTO_TCP && (option == 11 || option == 24 || option == 26);
}

static void read_it(int file, int level, int option)
{
    unsigned char value[512];
    memset(value, 0xa5, sizeof value);
    socklen_t length = sizeof value;
    if (getsockopt(file, level, option, value, &length)) {
        printf(" %s", strerrorname_np(errno));
        return;
    }
    printf(" %d bytes", length);
    if (is_never_the_same(level, option)) return;
    unsigned sum = 0;
    for (unsigned i = 0; i < sizeof value; i++) sum = sum * 31 + value[i];
    printf(" %08x", sum);
}

static void all(const char *name, int family, int type, int level)
{
    for (int option = 0; option < 256; option++) {
        const char *why = refused(level, option);
        if (why) {
            printf("%s %d: not compared, %s\n", name, option, why);
            continue;
        }
        int file = socket(family, type, 0), one = 1;
        printf("%s %d:", name, option);
        read_it(file, level, option);
        printf(", set %s,", setsockopt(file, level, option, &one, sizeof one) ? strerrorname_np(errno) : "ok");
        read_it(file, level, option);
        printf("\n");
        close(file);
    }
}

int main(void)
{
    all("socket", AF_INET, SOCK_STREAM, SOL_SOCKET);
    all("local socket", AF_UNIX, SOCK_STREAM, SOL_SOCKET);
    all("internet", AF_INET, SOCK_DGRAM, IPPROTO_IP);
    all("internet 6", AF_INET6, SOCK_DGRAM, IPPROTO_IPV6);
    all("stream", AF_INET, SOCK_STREAM, IPPROTO_TCP);
    all("datagram", AF_INET, SOCK_DGRAM, IPPROTO_UDP);
    return 0;
}
