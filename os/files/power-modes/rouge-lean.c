/* In the balanced mode, on mains, the processor leans to speed
 * (os/docs/power-modes.md, "Balanced on mains").
 *
 * power-profiles-daemon writes balance_performance there and reads it back
 * nowhere. Where this program finds that value while the mode is balanced and
 * the computer is on mains, it writes half the number the value stands for on
 * this processor. No mode of the daemon writes a number, so whatever holds that
 * one is this program's, and gets the daemon's value when the state is another
 * one, and at the program's end. It keeps no state and takes no calls.
 *
 * The number is asked of the kernel, once: one policy is given numbers until it
 * reads back as balance_performance, as intel_pstate does. A driver that reads
 * numbers back (amd_pstate) has none, and the program ends.
 *
 *     rouge-lean [DIR]    DIR stands for /sys/devices/system/cpu (tests)
 */
#include <errno.h>
#include <fcntl.h>
#include <glob.h>
#include <signal.h>
#include <stdio.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/inotify.h>
#include <sys/signalfd.h>
#include <unistd.h>

#include <systemd/sd-bus.h>
#include <systemd/sd-event.h>

#define DAEMON "org.freedesktop.UPower.PowerProfiles"
#define DAEMON_PATH "/org/freedesktop/UPower/PowerProfiles"
#define UPOWER "org.freedesktop.UPower"
#define UPOWER_PATH "/org/freedesktop/UPower"
#define THEIRS "balance_performance"
/* How long after a sign of change the files are read, in microseconds. */
#define SETTLE 200000
/* How much later than that the timer may fire: left at 0 it is 250 ms. */
#define SLACK 50000

static const char *cpu = "/sys/devices/system/cpu";
static sd_bus *bus;
static sd_event_source *timer;
static int watches = -1;
/* Half of balance_performance's number, as written and as read back. */
static char ours[8];

/* A property of a program that already runs; the call starts none. */
static int property(const char *name, const char *path, const char *member, const char *type,
                    sd_bus_message **reply) {
    sd_bus_message *call = NULL;
    int r = sd_bus_message_new_method_call(bus, &call, name, path, "org.freedesktop.DBus.Properties", "Get");
    if (r >= 0)
        r = sd_bus_message_append(call, "ss", name, member);
    if (r >= 0)
        r = sd_bus_message_set_auto_start(call, 0);
    if (r >= 0)
        r = sd_bus_call(bus, call, 5 * 1000000, NULL, reply);
    if (r >= 0)
        r = sd_bus_message_enter_container(*reply, 'v', type);
    sd_bus_message_unref(call);
    return r;
}

/* What the daemon writes for the state of now; NULL when that is not known. */
static const char *theirs_now(void) {
    sd_bus_message *mode = NULL, *battery = NULL;
    const char *name = NULL, *value = NULL;
    int on_battery = 0;

    if (property(DAEMON, DAEMON_PATH, "ActiveProfile", "s", &mode) >= 0 &&
        sd_bus_message_read(mode, "s", &name) >= 0) {
        if (!strcmp(name, "power-saver"))
            value = "power";
        else if (!strcmp(name, "performance"))
            value = "performance";
        else if (!strcmp(name, "balanced") &&
                 property(UPOWER, UPOWER_PATH, "OnBattery", "b", &battery) >= 0 &&
                 sd_bus_message_read(battery, "b", &on_battery) >= 0)
            value = on_battery ? "balance_power" : THEIRS;
    }
    sd_bus_message_unref(mode);
    sd_bus_message_unref(battery);
    return value;
}

/* What the file holds; "" for a policy whose processors are all offline, which
 * cannot be read. */
static const char *held(const char *path) {
    static char text[64];
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    ssize_t n = fd < 0 ? -1 : read(fd, text, sizeof text - 1);
    if (fd >= 0)
        close(fd);
    text[n > 0 ? n : 0] = 0;
    text[strcspn(text, "\n")] = 0;
    return text;
}

static int put(const char *path, const char *value) {
    int fd = open(path, O_WRONLY | O_TRUNC | O_CLOEXEC);
    int ok = fd >= 0 && write(fd, value, strlen(value)) >= 0;
    if (!ok)
        fprintf(stderr, "could not write %s to %s: %m\n", value, path);
    if (fd >= 0)
        close(fd);
    return ok;
}

/* The files that match cpu/PATTERN. Each is watched from then on: a write by
 * any program is a sign of change, the daemon's late ones included. */
static void find(const char *pattern, glob_t *found) {
    char full[512];
    snprintf(full, sizeof full, "%s/%s", cpu, pattern);
    if (glob(full, 0, NULL, found) != 0)
        found->gl_pathc = 0;
    for (size_t i = 0; watches >= 0 && i < found->gl_pathc; i++)
        inotify_add_watch(watches, found->gl_pathv[i], IN_MODIFY);
}

static void preferences(glob_t *found) {
    find("cpufreq/policy*/energy_performance_preference", found);
}

/* Every file that holds `from` gets `to`; how many did. */
static int replace(const char *from, const char *to) {
    glob_t found = {0};
    int count = 0;
    preferences(&found);
    for (size_t i = 0; i < found.gl_pathc; i++)
        if (!strcmp(held(found.gl_pathv[i]), from))
            count += put(found.gl_pathv[i], to);
    globfree(&found);
    return count;
}

/* What the files are to hold where the daemon writes `value`. */
static const char *wanted(const char *value) {
    return strcmp(value, THEIRS) ? value : ours;
}

static void look(void) {
    glob_t found = {0};
    const char *value, *now;

    /* A processor taken offline or brought back is a write to one of these. */
    find("cpu*/online", &found);
    globfree(&found);
    find("smt/control", &found);
    globfree(&found);

    if (!(value = theirs_now()))
        return;
    if (!replace(strcmp(value, THEIRS) ? ours : THEIRS, wanted(value)))
        return;
    /* The mode or the power may have changed between the question and the
     * write, and the daemon's write for it may have come before ours. */
    now = theirs_now();
    if (now && strcmp(now, value))
        replace(wanted(value), wanted(now));
}

/* Finds the number on the first policy that can be read, and leaves that one
 * with what the daemon writes now, or with what it held where that is not
 * known. So a start repairs the policy of one that was killed here. Returns 1
 * with `ours` set, 0 where there is no such number, -1 where the kernel takes
 * no write. */
static int ask_the_kernel(void) {
    glob_t found = {0};
    char before[64] = "", number[8];
    const char *path = NULL, *value, *now;
    int balance = 0, result = 0;

    preferences(&found);
    for (size_t i = 0; i < found.gl_pathc && !*before; i++) {
        path = found.gl_pathv[i];
        snprintf(before, sizeof before, "%s", held(path));
    }
    if (!*before)
        goto out;
    for (int n = 1; n < 256 && !balance; n++) {
        snprintf(number, sizeof number, "%d", n);
        if (!put(path, number)) {
            result = -1;
            break;
        }
        if (!strcmp(held(path), THEIRS))
            balance = n;
    }
    if (balance / 2) {
        /* It has to read back as a number, or it is not told from a mode's. */
        snprintf(ours, sizeof ours, "%d", balance / 2);
        result = put(path, ours) && !strcmp(held(path), ours);
    }
    for (value = theirs_now();; value = now) {
        put(path, value ? value : before);
        now = theirs_now();
        if (!now || (value && !strcmp(now, value)))
            break;
    }
    if (result == 1)
        fprintf(stderr, "balance_performance is %d here, on mains balanced writes %s\n", balance, ours);
out:
    globfree(&found);
    return result;
}

static int on_timer(sd_event_source *source, uint64_t at, void *data) {
    look();
    return 0;
}

/* Looks once, a moment after the first of any number of signs. */
static void soon(void) {
    int enabled = SD_EVENT_OFF;
    sd_event_source_get_enabled(timer, &enabled);
    if (enabled != SD_EVENT_OFF)
        return;
    sd_event_source_set_time_relative(timer, SETTLE);
    sd_event_source_set_enabled(timer, SD_EVENT_ONESHOT);
}

static int on_signal(sd_bus_message *message, void *data, sd_bus_error *error) {
    soon();
    return 0;
}

/* Stopped: what holds our number gets the daemon's value. Done here and not
 * after the loop, which closes the bus as it ends. */
static int on_stop(sd_event_source *source, const struct signalfd_siginfo *info, void *data) {
    const char *value = theirs_now();
    replace(ours, value ? value : THEIRS);
    return sd_event_exit(sd_event_source_get_event(source), 0);
}

static int on_write(sd_event_source *source, int fd, uint32_t events, void *data) {
    char buffer[4096];
    while (read(fd, buffer, sizeof buffer) > 0)
        ;
    soon();
    return 0;
}

int main(int argc, char **argv) {
    static const char *const signs[] = {
        "type='signal',path='" DAEMON_PATH "',member='PropertiesChanged'",
        "type='signal',path='" UPOWER_PATH "',member='PropertiesChanged'",
        "type='signal',path='/org/freedesktop/login1',member='PrepareForSleep'",
        "type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='" DAEMON "'",
        "type='signal',sender='org.freedesktop.DBus',member='NameOwnerChanged',arg0='" UPOWER "'",
    };
    sd_event *event = NULL;
    int r;

    if (argc > 1)
        cpu = argv[1];
    setvbuf(stderr, NULL, _IOLBF, 0);
    sigset_t stop;
    sigemptyset(&stop);
    sigaddset(&stop, SIGTERM);
    sigaddset(&stop, SIGINT);
    sigprocmask(SIG_BLOCK, &stop, NULL);

    if ((r = sd_event_default(&event)) < 0 ||
        (r = sd_event_add_signal(event, NULL, SIGTERM, on_stop, NULL)) < 0 ||
        (r = sd_event_add_signal(event, NULL, SIGINT, on_stop, NULL)) < 0 ||
        (r = sd_bus_open_system(&bus)) < 0 ||
        (r = sd_bus_attach_event(bus, event, SD_EVENT_PRIORITY_NORMAL)) < 0 ||
        (r = sd_bus_set_exit_on_disconnect(bus, 1)) < 0)
        goto failed;
    for (size_t i = 0; i < sizeof signs / sizeof *signs; i++)
        if ((r = sd_bus_add_match(bus, NULL, signs[i], on_signal, NULL)) < 0)
            goto failed;
    if ((r = ask_the_kernel()) == 0) {
        fprintf(stderr, "this driver does not say what number balance_performance is: nothing to do\n");
        return 0;
    }
    if (r < 0)
        return 1;
    if ((watches = inotify_init1(IN_NONBLOCK | IN_CLOEXEC)) < 0) {
        r = -errno;
        goto failed;
    }
    if ((r = sd_event_add_io(event, NULL, watches, EPOLLIN, on_write, NULL)) < 0 ||
        (r = sd_event_add_time_relative(event, &timer, CLOCK_MONOTONIC, 0, SLACK, on_timer, NULL)) < 0)
        goto failed;

    return sd_event_loop(event) == 0 ? 0 : 1;
failed:
    fprintf(stderr, "cannot start: %s\n", strerror(-r));
    return 1;
}
