/* In the balanced mode, on mains, the processor leans to speed
 * (os/docs/power-modes.md, "Balanced on mains").
 *
 * power-profiles-daemon writes balance_performance there and reads it back
 * nowhere. Where this program finds that value while the mode is balanced and
 * the computer is on mains, it writes performance. It writes nothing else, but
 * to undo a write of its own that the daemon's overtook, and at its end to put
 * balance_performance back. It keeps no state and takes no calls.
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
#define OURS "performance"
#define THEIRS "balance_performance"
/* How long after a sign of change the files are read, in microseconds. */
#define SETTLE 200000
/* How much later than that the timer may fire: left at 0 it is 250 ms. */
#define SLACK 50000

static const char *cpu = "/sys/devices/system/cpu";
static sd_bus *bus;
static sd_event_source *timer;
static int watches = -1;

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
            value = OURS;
        else if (!strcmp(name, "balanced") &&
                 property(UPOWER, UPOWER_PATH, "OnBattery", "b", &battery) >= 0 &&
                 sd_bus_message_read(battery, "b", &on_battery) >= 0)
            value = on_battery ? "balance_power" : THEIRS;
    }
    sd_bus_message_unref(mode);
    sd_bus_message_unref(battery);
    return value;
}

static int balanced(void) {
    sd_bus_message *mode = NULL;
    const char *name = NULL;
    int yes = property(DAEMON, DAEMON_PATH, "ActiveProfile", "s", &mode) >= 0 &&
              sd_bus_message_read(mode, "s", &name) >= 0 && !strcmp(name, "balanced");
    sd_bus_message_unref(mode);
    return yes;
}

/* False for a policy whose processors are all offline: it cannot be read. */
static int holds(const char *path, const char *value) {
    char text[64];
    int fd = open(path, O_RDONLY | O_CLOEXEC);
    if (fd < 0)
        return 0;
    ssize_t n = read(fd, text, sizeof text - 1);
    close(fd);
    if (n <= 0)
        return 0;
    text[n] = 0;
    text[strcspn(text, "\n")] = 0;
    return !strcmp(text, value);
}

static void put(const char *path, const char *value) {
    int fd = open(path, O_WRONLY | O_TRUNC | O_CLOEXEC);
    if (fd < 0 || write(fd, value, strlen(value)) < 0)
        fprintf(stderr, "could not write %s to %s: %m\n", value, path);
    if (fd >= 0)
        close(fd);
}

/* The files that match cpu/PATTERN. Each is watched from then on: a write by
 * any program is a sign of change, the daemon's late ones included. */
static void find(const char *pattern, glob_t *found) {
    char full[512];
    snprintf(full, sizeof full, "%s/%s", cpu, pattern);
    if (glob(full, 0, NULL, found) != 0)
        found->gl_pathc = 0;
    for (size_t i = 0; i < found->gl_pathc; i++)
        inotify_add_watch(watches, found->gl_pathv[i], IN_MODIFY);
}

static void preferences(glob_t *found) {
    find("cpufreq/policy*/energy_performance_preference", found);
}

/* Every file that holds `from` gets `to`. */
static void replace(const char *from, const char *to) {
    glob_t found = {0};
    preferences(&found);
    for (size_t i = 0; i < found.gl_pathc; i++)
        if (holds(found.gl_pathv[i], from))
            put(found.gl_pathv[i], to);
    globfree(&found);
}

static void look(void) {
    glob_t found = {0};
    const char *value;
    int due = 0;

    /* A processor taken offline or brought back is a write to one of these. */
    find("cpu*/online", &found);
    globfree(&found);
    find("smt/control", &found);
    globfree(&found);

    preferences(&found);
    for (size_t i = 0; i < found.gl_pathc; i++)
        due |= holds(found.gl_pathv[i], THEIRS);
    globfree(&found);
    if (!due || !(value = theirs_now()) || strcmp(value, THEIRS))
        return;
    replace(THEIRS, OURS);
    /* The mode or the power may have changed between the question and the
     * write, and the daemon's write for it may have come before ours. */
    value = theirs_now();
    if (value && strcmp(value, THEIRS) && strcmp(value, OURS))
        replace(OURS, value);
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

/* Stopped: balance_performance goes back where ours is still in place. Done
 * here and not after the loop, which closes the bus as it ends. */
static int on_stop(sd_event_source *source, const struct signalfd_siginfo *info, void *data) {
    if (balanced())
        replace(OURS, THEIRS);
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
