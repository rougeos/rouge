/* What a controller tells and takes, byte for byte: whole events, nothing touched beyond the answer, and
   nothing decided by what the bytes look like. Needs root and the kernel's module uinput. */
#include "show.h"
#include <dirent.h>
#include <fcntl.h>
#include <linux/input.h>
#include <linux/uinput.h>
#include <pthread.h>
#include <sys/ioctl.h>
#include <sys/mman.h>

static int played, controller;

/* All but the time, and the bytes as they are beyond the answer. */
static void show_bytes(const unsigned char *bytes, long got, long size)
{
    for (long at = 0; at + 16 <= got; at += 16) {
        struct input_event event;
        memcpy(&event, bytes + at, sizeof event);
        printf("  event %d %d %d\n", event.type, event.code, event.value);
    }
    printf("  beyond:");
    for (long at = got < 0 ? 0 : got; at < size; at++)
        if (bytes[at] != 0xaa)
            printf(" %ld=%02x", at, bytes[at]);
    printf(" end\n");
}

static void drain(void)
{
    struct input_event events[32];
    while (read(controller, events, sizeof events) > 0) ;
}

static void move(int value)
{
    struct input_event events[2] = { { .type = EV_ABS, .code = ABS_X, .value = value }, { .type = EV_SYN } };
    SHOW(write(played, events, sizeof events));
}

static void sizes(int file, const char *name)
{
    const int asked[] = { 0, 8, 16, 20, 23, 24, 31, 32, 33, 48, 100 };
    int value = 1;
    for (unsigned i = 0; i < sizeof asked / sizeof *asked; i++) {
        unsigned char bytes[128];
        drain();
        move(value += 1);
        memset(bytes, 0xaa, sizeof bytes);
        printf("%s %d:\n", name, asked[i]);
        long got = SHOW(read(file, bytes, asked[i]));
        show_bytes(bytes, got, sizeof bytes);
    }
}

static int last_value(void)
{
    struct input_absinfo range = { 0 };
    ioctl(controller, EVIOCGABS(ABS_X), &range);
    return range.value;
}

static void many(int file, const char *name)
{
    static struct input_event events[700];
    const long counts[] = { 1, 15, 17 * 16, 255 * 16, 256 * 16, 257 * 16, 258 * 16, 700 * 16, 100, 0 };
    for (unsigned i = 0; i < sizeof counts / sizeof *counts; i++) {
        for (int j = 0; j < 700; j++)
            events[j] = (struct input_event){ .type = EV_ABS, .code = ABS_X, .value = (i + 1) * 1000 + j };
        printf("%s takes %ld: ", name, counts[i]);
        fflush(stdout);
        SHOW(write(file, events, counts[i]));
        NUMBER("  then at", last_value());
    }
    /* Other bytes than events look like: the device decides what they are. */
    events[0] = (struct input_event){ .type = 0x4444, .code = 1, .value = 1 };
    events[1] = (struct input_event){ .type = EV_ABS, .code = ABS_X, .value = -77 };
    SHOW(write(file, events, 2 * sizeof *events));
    NUMBER("  then at", last_value());
}

static void over_the_end(int file, const char *name)
{
    char *pages = mmap(0, 8192, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    munmap(pages + 4096, 4096);
    struct input_event *events = (void *)(pages + 4096 - 2 * sizeof *events);
    events[0] = (struct input_event){ .type = EV_ABS, .code = ABS_X, .value = 31 };
    events[1] = (struct input_event){ .type = EV_ABS, .code = ABS_X, .value = 32 };
    printf("%s, the third not there: ", name);
    fflush(stdout);
    SHOW(write(file, events, 3 * sizeof *events));
    NUMBER("  then at", last_value());
    drain();
    move(5);
    printf("%s, into the end: ", name);
    fflush(stdout);
    SHOW(read(controller, pages + 4096 - 16, 64));
    drain();
}

static void bits(void)
{
    static const struct { const char *name; unsigned code; } asked[] = {
#define ASK(request) { #request, request }
        ASK(EVIOCGBIT(0, 4)), ASK(EVIOCGBIT(0, 8)), ASK(EVIOCGBIT(0, 64)), ASK(EVIOCGBIT(EV_KEY, 200)),
        ASK(EVIOCGBIT(EV_KEY, 4)), ASK(EVIOCGBIT(EV_REL, 64)), ASK(EVIOCGBIT(EV_ABS, 64)),
        ASK(EVIOCGBIT(EV_MSC, 64)), ASK(EVIOCGBIT(EV_SW, 64)), ASK(EVIOCGBIT(EV_LED, 64)),
        ASK(EVIOCGBIT(EV_SND, 64)), ASK(EVIOCGBIT(EV_FF, 64)), ASK(EVIOCGBIT(EV_REP, 64)),
        ASK(EVIOCGKEY(200)), ASK(EVIOCGLED(64)), ASK(EVIOCGSND(64)), ASK(EVIOCGSW(64)), ASK(EVIOCGPROP(64)),
    };
    for (unsigned i = 0; i < sizeof asked / sizeof *asked; i++) {
        unsigned char bytes[256];
        memset(bytes, 0xaa, sizeof bytes);
        long got = show(asked[i].name, ioctl(controller, asked[i].code, bytes));
        printf("  ");
        for (unsigned at = 0; at < sizeof bytes; at++)
            if (bytes[at] != 0xaa)
                printf("%u=%02x ", at, bytes[at]);
        printf("%ld\n", got);
    }
}

/* Files that are no controller keep their bytes, whatever they look like. */
static void others(void)
{
    struct input_event events[3] = { { { 1, 2 }, EV_KEY, 3, 4 }, { { 5, 6 }, EV_ABS, 7, 8 }, { { 9, 10 }, EV_SYN, 11, 12 } };
    unsigned char back[64];
    int file = open("events", O_CREAT | O_RDWR | O_TRUNC, 0600), pipe_ends[2];
    SHOW(write(file, events, sizeof events));
    lseek(file, 0, SEEK_SET);
    SHOW(read(file, back, 24));
    HOLDS(!memcmp(back, events, 24));
    pipe(pipe_ends);
    SHOW(write(pipe_ends[1], events, sizeof events));
    SHOW(read(pipe_ends[0], back, sizeof back));
    HOLDS(!memcmp(back, events, sizeof events));
    close(file);
}

static int waits_at;
static volatile int waiter;
static unsigned char arrived[64];

static void *wait_at_pipe(void *unused)
{
    waiter = syscall(SYS_gettid);
    long got = read(waits_at, arrived, 24);
    return (void *)got;
}

static int sleeps(int thread)
{
    char path[64], text[256] = "";
    snprintf(path, sizeof path, "/proc/self/task/%d/stat", thread);
    int file = open(path, O_RDONLY);
    read(file, text, sizeof text - 1);
    close(file);
    char *state = strrchr(text, ')');
    return state && state[2] == 'S';
}

/* A read that waits at a pipe stays at the pipe when its number is given to the controller meanwhile. */
static void replaced_while_waiting(void)
{
    unsigned char sent[24];
    pthread_t thread;
    void *got;
    int ends[2];
    for (int i = 0; i < 24; i++)
        sent[i] = i + 1;
    memset(arrived, 0xaa, sizeof arrived);
    pipe(ends);
    waits_at = ends[0];
    pthread_create(&thread, 0, wait_at_pipe, 0);
    for (int i = 0; i < 500 && !(waiter && sleeps(waiter)); i++)
        usleep(10000);
    usleep(100000);
    SHOW(dup2(controller, waits_at));
    SHOW(write(ends[1], sent, sizeof sent));
    pthread_join(thread, &got);
    NUMBER("arrived", (long)got);
    HOLDS(!memcmp(arrived, sent, sizeof sent));
}

static int open_beside(void)
{
    char folder[128] = "", path[300];
    int file = -1;
    ioctl(played, UI_GET_SYSNAME(64), folder);
    snprintf(path, sizeof path, "/sys/devices/virtual/input/%.60s", folder);
    DIR *entries = opendir(path);
    for (struct dirent *entry; entries && (entry = readdir(entries));)
        if (!strncmp(entry->d_name, "event", 5)) {
            snprintf(path, sizeof path, "/dev/input/%s", entry->d_name);
            for (int i = 0; i < 100 && (file = open(path, O_RDWR | O_NONBLOCK)) < 0; i++)
                usleep(10000);
        }
    if (entries)
        closedir(entries);
    return file;
}

int main(void)
{
    struct uinput_setup setup = { .id = { BUS_USB, 0x1234, 0x5679, 1 }, .name = "a test's second controller" };
    struct uinput_abs_setup axis = { .code = ABS_X, .absinfo = { .minimum = -100000, .maximum = 100000 } };

    others();
    played = open("/dev/uinput", O_RDWR | O_NONBLOCK);
    if (played < 0) {
        puts("no controllers here");
        return 0;
    }
    ioctl(played, UI_SET_EVBIT, EV_KEY);
    ioctl(played, UI_SET_KEYBIT, BTN_SOUTH);
    ioctl(played, UI_SET_EVBIT, EV_ABS);
    SHOW(ioctl(played, UI_ABS_SETUP, &axis));
    SHOW(ioctl(played, UI_DEV_SETUP, &setup));
    SHOW(ioctl(played, UI_DEV_CREATE));
    usleep(100000);
    controller = open_beside();
    HOLDS(controller >= 0);

    sizes(controller, "read");
    drain();
    many(controller, "the controller");
    many(played, "the played one");
    over_the_end(controller, "the controller");
    over_the_end(played, "the played one");
    bits();
    replaced_while_waiting();
    SHOW(ioctl(played, UI_DEV_DESTROY));
    return 0;
}
