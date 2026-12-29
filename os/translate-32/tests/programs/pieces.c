/* A controller read and written in several pieces at once: whole events, each piece for itself, as the
   kernel does it. Needs root and the kernel's module uinput. */
#include "show.h"
#include <dirent.h>
#include <fcntl.h>
#include <linux/input.h>
#include <linux/uinput.h>
#include <sys/ioctl.h>
#include <sys/uio.h>

static int played, controller;

static void drain(void)
{
    struct input_event events[32];
    while (read(controller, events, sizeof events) > 0)
        ;
}

static void move(int value)
{
    struct input_event events[2] = { { .type = EV_ABS, .code = ABS_X, .value = value }, { .type = EV_SYN } };
    write(played, events, sizeof events);
}

/* Reads into pieces of these lengths, and shows what arrived in each. */
static void read_pieces(const char *what, int first, int second)
{
    unsigned char bytes[2][64];
    struct iovec pieces[2] = { { bytes[0], first }, { bytes[1], second } };
    static int value;
    drain();
    move(++value);
    memset(bytes, 0xaa, sizeof bytes);
    printf("%s, %d and %d:\n", what, first, second);
    SHOW(readv(controller, pieces, 2));
    for (int i = 0; i < 2; i++) {
        struct input_event event;
        memcpy(&event, bytes[i], sizeof event);
        int untouched = 0;
        for (int at = 0; at < 64; at++)
            untouched += bytes[i][at] == 0xaa;
        printf("  piece %d: event %d %d %d, %d bytes untouched\n", i, event.type, event.code,
               event.value, untouched);
    }
}

static void write_pieces(int file, const char *name, int second)
{
    struct input_event events[3] = { { .type = EV_ABS, .code = ABS_X, .value = 11 },
                                     { .type = EV_ABS, .code = ABS_X, .value = 22 },
                                     { .type = EV_ABS, .code = ABS_X, .value = 33 } };
    struct iovec pieces[3] = { { &events[0], 16 }, { &events[1], second }, { &events[2], 16 } };
    struct input_absinfo range = { 0 };
    move(0);
    printf("%s takes pieces with %d in the middle: ", name, second);
    fflush(stdout);
    SHOW(writev(file, pieces, 3));
    ioctl(controller, EVIOCGABS(ABS_X), &range);
    NUMBER("  then at", range.value);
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
    struct uinput_setup setup = { .id = { BUS_USB, 0x1234, 0x567a, 1 }, .name = "a test's third controller" };
    struct uinput_abs_setup axis = { .code = ABS_X, .absinfo = { .minimum = -100000, .maximum = 100000 } };

    played = open("/dev/uinput", O_RDWR | O_NONBLOCK);
    if (played < 0) {
        puts("no controllers here");
        return 0;
    }
    ioctl(played, UI_SET_EVBIT, EV_ABS);
    ioctl(played, UI_ABS_SETUP, &axis);
    ioctl(played, UI_DEV_SETUP, &setup);
    SHOW(ioctl(played, UI_DEV_CREATE));
    usleep(100000);
    controller = open_beside();
    HOLDS(controller >= 0);

    read_pieces("whole events", 16, 16);
    read_pieces("room for more than there is", 48, 16);
    read_pieces("a piece and a half", 24, 16);
    read_pieces("too small first", 8, 16);
    read_pieces("too small second", 16, 8);
    read_pieces("an empty first", 0, 16);
    write_pieces(controller, "the controller", 16);
    write_pieces(controller, "the controller", 8);
    write_pieces(played, "the played one", 16);
    SHOW(ioctl(played, UI_DEV_DESTROY));
    return 0;
}
