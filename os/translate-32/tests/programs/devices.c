/* Requests to devices. What is not there is only named; the emulated devices need root and the kernel's
   modules uinput, joydev, vgem, vkms and ntsync. */
#include "show.h"
#include <dirent.h>
#include <fcntl.h>
#include <linux/fiemap.h>
#include <linux/fs.h>
#include <linux/input.h>
#include <linux/joystick.h>
#include <linux/uinput.h>
#include <poll.h>
#include <pthread.h>
#include <pty.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <termios.h>

static void terminals(void)
{
    int one, two, number = -1;
    struct termios how;
    struct winsize size = { 24, 80, 0, 0 }, got;
    char name[64];
    if (openpty(&one, &two, name, 0, &size)) {
        puts("no terminals here");
        return;
    }
    SHOW(tcgetattr(two, &how));
    printf("%x %x %d\n", how.c_iflag, how.c_lflag, how.c_cc[VEOF]);
    cfmakeraw(&how);
    SHOW(tcsetattr(two, TCSADRAIN, &how));
    SHOW(ioctl(two, TIOCGWINSZ, &got));
    printf("%d %d\n", got.ws_row, got.ws_col);
    SHOW(ioctl(one, TIOCGPTN, &number) == 0 && number >= 0);
    write(one, "typed", 5);
    /* The terminal hands it over a moment later. */
    poll(&(struct pollfd){ two, POLLIN }, 1, 1000);
    SHOW(ioctl(two, FIONREAD, &number));
    NUMBER("waits", number);
    number = 1;
    SHOW(ioctl(two, FIONBIO, &number));
    SHOW(fcntl(two, F_GETFL) & O_NONBLOCK);
    SHOW(ioctl(two, FIOCLEX));
    SHOW(ioctl(99, TCGETS, &how));
    close(one);
    close(two);
}

static void marks(void)
{
    int file = open("marks", O_CREAT | O_RDWR, 0600), number = 0;
    struct fsxattr more;
    char room[sizeof(struct fiemap) + 4 * sizeof(struct fiemap_extent)] = "";
    struct fiemap *map = (void *)room;
    SHOW(ioctl(file, FS_IOC_GETFLAGS, &number));
    printf("%x\n", number);
    SHOW(ioctl(file, FS_IOC_SETFLAGS, &number));
    SHOW(ioctl(file, FS_IOC_FSGETXATTR, &more));
    SHOW(ioctl(file, FICLONE, 99));
    SHOW(ioctl(file, FIGETBSZ, &number));
    write(file, "x", 1);
    fsync(file);
    map->fm_length = ~0ULL, map->fm_extent_count = 4;
    SHOW(ioctl(file, FS_IOC_FIEMAP, map));
    NUMBER("parts", map->fm_mapped_extents);
    SHOW(ioctl(file, TCGETS, room));
    SHOW(ioctl(file, _IOWR('d', 0x46, long[2]), (void *)1));
    close(file);
}

/* --- A controller, played by this program --------------------------------------------------------- */

static int played;
static struct uinput_ff_upload asked;
static int asked_to_erase = -1, told_to_play = -1;

static void *play(void *unused)
{
    struct input_event event;
    while (asked_to_erase < 0) {
        if (read(played, &event, sizeof event) != sizeof event)
            return "short";
        if (event.type == EV_UINPUT && event.code == UI_FF_UPLOAD) {
            asked.request_id = event.value;
            if (ioctl(played, UI_BEGIN_FF_UPLOAD, &asked)) return "begin";
            asked.retval = 0;
            if (ioctl(played, UI_END_FF_UPLOAD, &asked)) return "end";
        } else if (event.type == EV_UINPUT && event.code == UI_FF_ERASE) {
            struct uinput_ff_erase erase = { .request_id = event.value };
            ioctl(played, UI_BEGIN_FF_ERASE, &erase);
            asked_to_erase = erase.effect_id;
            ioctl(played, UI_END_FF_ERASE, &erase);
        } else if (event.type == EV_FF && event.value > told_to_play)
            told_to_play = event.value;
    }
    return "all";
}

static void tell(int type, int code, int value)
{
    struct input_event event = { .type = type, .code = code, .value = value };
    SHOW(write(played, &event, sizeof event));
}

static void show_event(const struct input_event *event)
{
    printf("event %d %d %d, time %s\n", event->type, event->code, event->value, event->input_event_sec > 1000 ? "there" : "MISSING");
}

static int open_beside(const char *kind)
{
    char folder[128], path[300];
    int file = -1;
    ioctl(played, UI_GET_SYSNAME(64), folder + 32);
    snprintf(path, sizeof path, "/sys/devices/virtual/input/%.60s", folder + 32);
    DIR *entries = opendir(path);
    for (struct dirent *entry; entries && (entry = readdir(entries));)
        if (!strncmp(entry->d_name, kind, strlen(kind))) {
            snprintf(path, sizeof path, "/dev/input/%s", entry->d_name);
            for (int i = 0; i < 100 && (file = open(path, O_RDWR)) < 0 && (file = open(path, O_RDONLY)) < 0; i++)
                usleep(10000);
        }
    if (entries) closedir(entries);
    return file;
}

static void controllers(void)
{
    struct uinput_setup setup = { .id = { BUS_USB, 0x1234, 0x5678, 1 }, .name = "a test's controller", .ff_effects_max = 4 };
    struct uinput_abs_setup axis = { .code = ABS_X, .absinfo = { .minimum = -100, .maximum = 100 } };
    struct input_event events[8];
    char name[64] = "";
    unsigned char keys[KEY_MAX / 8 + 1] = "";
    int number = 0;

    played = open("/dev/uinput", O_RDWR);
    if (played < 0) {
        puts("no controllers here");
        return;
    }
    SHOW(ioctl(played, UI_GET_VERSION, &number));
    SHOW(ioctl(played, UI_SET_EVBIT, EV_KEY));
    SHOW(ioctl(played, UI_SET_KEYBIT, BTN_SOUTH));
    SHOW(ioctl(played, UI_SET_EVBIT, EV_ABS));
    SHOW(ioctl(played, UI_SET_EVBIT, EV_FF));
    SHOW(ioctl(played, UI_SET_FFBIT, FF_RUMBLE));
    SHOW(ioctl(played, UI_SET_FFBIT, FF_PERIODIC));
    SHOW(ioctl(played, UI_SET_PHYS, "test/0"));
    SHOW(ioctl(played, UI_ABS_SETUP, &axis));
    SHOW(ioctl(played, UI_DEV_SETUP, &setup));
    SHOW(ioctl(played, UI_DEV_CREATE));
    usleep(100000);
    int file = open_beside("event"), older = open_beside("js");
    HOLDS(file >= 0);
    SHOW(ioctl(file, EVIOCGNAME(sizeof name), name));
    puts(name);
    SHOW(ioctl(file, EVIOCGPHYS(sizeof name), name));
    puts(name);
    struct input_id id;
    SHOW(ioctl(file, EVIOCGID, &id));
    printf("%x %x\n", id.vendor, id.product);
    SHOW(ioctl(file, EVIOCGBIT(EV_KEY, sizeof keys), keys));
    printf("%d\n", keys[BTN_SOUTH / 8] >> BTN_SOUTH % 8 & 1);
    struct input_absinfo range;
    SHOW(ioctl(file, EVIOCGABS(ABS_X), &range));
    printf("%d %d\n", range.minimum, range.maximum);

    tell(EV_KEY, BTN_SOUTH, 1);
    tell(EV_ABS, ABS_X, 55);
    tell(EV_SYN, SYN_REPORT, 0);
    SHOW(read(file, events, sizeof *events));
    show_event(events);
    SHOW(read(file, events, sizeof events));
    show_event(events);
    show_event(events + 1);
    struct input_event three[3] = { { .type = EV_KEY, .code = BTN_SOUTH }, { .type = EV_ABS, .code = ABS_X, .value = -7 }, { .type = EV_SYN } };
    SHOW(write(played, three, sizeof three));
    SHOW(read(file, events, 2 * sizeof *events) / 16 > 0);
    show_event(events);
    SHOW(read(file, events, 8));
    fcntl(file, F_SETFL, O_NONBLOCK);
    while (read(file, events, sizeof events) > 0) ;
    SHOW(read(file, events, sizeof *events));
    SHOW(read(file, events, sizeof events));

    if (older >= 0) {
        struct js_event first[3];
        unsigned char axes = 0;
        SHOW(ioctl(older, JSIOCGAXES, &axes));
        NUMBER("axes", axes);
        SHOW(read(older, first, sizeof first) % 8);
        printf("%x %x\n", first[0].type, first[1].type);
        close(older);
    } else
        puts("no older controllers here");

    pthread_t thread;
    void *answer;
    pthread_create(&thread, 0, play, 0);
    struct ff_effect shake = { .type = FF_RUMBLE, .id = -1, .u.rumble = { 0x1234, 0x5678 }, .replay = { 100, 5 } };
    SHOW(ioctl(file, EVIOCSFF, &shake));
    NUMBER("number", shake.id);
    printf("%d %x %x %d\n", asked.effect.type, asked.effect.u.rumble.strong_magnitude, asked.effect.u.rumble.weak_magnitude, asked.effect.replay.length);
    struct input_event go = { .type = EV_FF, .code = shake.id, .value = 3 };
    SHOW(write(file, &go, sizeof go));
    while (told_to_play < 0) usleep(1000);
    SHOW(ioctl(file, EVIOCRMFF, shake.id));
    pthread_join(thread, &answer);
    printf("%s: played %d, erased %d\n", (char *)answer, told_to_play, asked_to_erase);
    SHOW(ioctl(played, UI_DEV_DESTROY));
    close(file);
    close(played);
}

/* --- Graphics ------------------------------------------------------------------------------------- */

struct version { int major, minor, patch; size_t name_length; char *name; size_t date_length; char *date; size_t text_length; char *text; };
struct picture { unsigned type, sequence; long seconds, microseconds; };
struct buffer { unsigned id, width, height, format, flags, handles[4], pitches[4], offsets[4]; unsigned long long modifiers[4]; };
struct dumb { unsigned height, width, bits, flags, handle, pitch; unsigned long long size; };

static void graphics(const char *path)
{
    int file = open(path, O_RDWR);
    char name[32] = "", text[64] = "";
    struct version version = { .name_length = sizeof name - 1, .name = name, .text_length = 3, .text = text };
    if (file < 0) {
        printf("%s: not here\n", path);
        return;
    }
    SHOW(ioctl(file, _IOWR('d', 0x00, struct version), &version));
    printf("%s %s %d %d\n", name, text, (int)version.name_length, (int)version.text_length);
    struct { size_t length; char *name; } unique = { 31, name };
    SHOW(ioctl(file, _IOWR('d', 0x01, unique), &unique));
    NUMBER("length", unique.length);
    struct { int index, known; unsigned long numbers[4]; } client = { 0 };
    SHOW(ioctl(file, _IOWR('d', 0x05, client), &client));
    struct { unsigned long long what, value; } can = { 1 };
    SHOW(ioctl(file, _IOWR('d', 0x0c, can), &can));
    NUMBER("can", can.value);
    struct dumb dumb = { .height = 64, .width = 64, .bits = 32 };
    SHOW(ioctl(file, _IOWR('d', 0xb2, dumb), &dumb));
    printf("%u %llu\n", dumb.pitch, dumb.size);
    struct { unsigned handle, gap; unsigned long long offset; } map = { dumb.handle };
    SHOW(ioctl(file, _IOWR('d', 0xb3, map), &map));
    unsigned *pixels = mmap64(0, dumb.size, PROT_READ | PROT_WRITE, MAP_SHARED, file, map.offset);
    if (pixels != MAP_FAILED) {
        pixels[5] = 0x123456;
        NUMBER("pixel", pixels[5]);
    }
    struct { unsigned handle, flags; int file; } prime = { dumb.handle, O_CLOEXEC | O_RDWR };
    SHOW(ioctl(file, _IOWR('d', 0x2d, prime), &prime));
    unsigned long long sync = 3;
    SHOW(ioctl(prime.file, _IOW('b', 0, unsigned long long), &sync));
    SHOW(ioctl(prime.file, _IOW('b', 1, const char *), "a name"));
    struct buffer buffer = { .width = 64, .height = 64, .format = 0x34325258, .handles = { dumb.handle }, .pitches = { dumb.pitch } };
    SHOW(ioctl(file, _IOWR('d', 0xb8, buffer), &buffer));
    HOLDS(buffer.width == 64);
    struct picture picture = { 0 };
    SHOW(ioctl(file, _IOWR('d', 0x3a, picture), &picture));
    SHOW(ioctl(file, _IOWR('d', 0x46, long[2]), &picture));
    /* Intel's request for a value has this code; another driver has its own under it. */
    SHOW(ioctl(file, _IOWR('d', 0x46, long[2]), (void *)1));
    close(file);
}

static void windows_ways(void)
{
    int file = open("/dev/ntsync", O_RDWR);
    if (file < 0) {
        puts("no Windows ways here");
        return;
    }
    struct { unsigned count, most; } number = { 1, 2 };
    int semaphore;
    WORKS(semaphore = ioctl(file, _IOW('N', 0x80, number), &number));
    unsigned objects[1] = { semaphore };
    struct { unsigned long long limit, objects; unsigned count, index, flags, owner, alert, gap; } wait = { 1, (unsigned long)objects, 1, 0, 0, 5 };
    SHOW(ioctl(file, _IOWR('N', 0x82, wait), &wait));
    SHOW(ioctl(file, _IOWR('N', 0x82, wait), &wait));
    unsigned more = 1;
    SHOW(ioctl(semaphore, _IOWR('N', 0x81, unsigned), &more));
    NUMBER("before", more);
    close(file);
}

int main(void)
{
    terminals();
    marks();
    controllers();
    graphics("/dev/dri/card0");
    graphics("/dev/dri/card1");
    graphics("/dev/dri/renderD128");
    windows_ways();
    return 0;
}
