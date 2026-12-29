/* Clocks and timers, in the forms that end in 2038 and in the later ones. */
#include "show.h"
#include <sched.h>
#include <signal.h>
#include <sys/time.h>
#include <sys/timerfd.h>
#include <sys/timex.h>
#include <time.h>

struct later { long long seconds, nanoseconds; };
struct later_two { struct later often, next; };

/* That a time is near another. */
#define NEAR(name, a, b) printf("%s: %s\n", name, (a) - (b) <= 2 && (b) - (a) <= 2 ? "near" : "FAR")

static void clocks(void)
{
    struct timespec now, step;
    struct later later;
    struct timeval day;
    struct timezone zone = { 5, 5 };
    long seconds = 0;
    SHOW(clock_gettime(CLOCK_REALTIME, &now));
    SHOW(syscall(403, CLOCK_REALTIME, &later));
    NEAR("later form", (long long)now.tv_sec, later.seconds);
    SHOW(gettimeofday(&day, &zone));
    printf("%d %d\n", zone.tz_minuteswest, zone.tz_dsttime);
    NEAR("day", (long long)now.tv_sec, (long long)day.tv_sec);
    NEAR("time", (long long)now.tv_sec, (long long)syscall(SYS_time, &seconds));
    NEAR("time by address", (long long)now.tv_sec, (long long)seconds);
    for (int clock = 0; clock < 13; clock++) {
        int answer = clock_gettime(clock, &now);
        printf("clock %d: %s", clock, answer ? strerrorname_np(errno) : "goes");
        answer = clock_getres(clock, &step);
        printf(", step %ld\n", answer ? -1 : step.tv_nsec);
    }
    SHOW(syscall(SYS_clock_gettime, CLOCK_REALTIME, 8));
    SHOW(syscall(403, CLOCK_REALTIME, 8));
    SHOW(syscall(SYS_clock_gettime, 99, &now));
    SHOW(syscall(406, CLOCK_MONOTONIC, &later));
    printf("%lld\n", later.nanoseconds);
    long long before = 0;
    int back = 0;
    for (int i = 0; i < 10000; i++) {
        clock_gettime(CLOCK_MONOTONIC, &now);
        long long at = now.tv_sec * 1000000000LL + now.tv_nsec;
        back += at < before;
        before = at;
    }
    NUMBER("went back", back);
    struct timex about = { 0 };
    SHOW(adjtimex(&about) >= 0);
    HOLDS(about.tick == 10000 && about.time.tv_sec > 1600000000);
    SHOW(syscall(SYS_clock_adjtime, CLOCK_REALTIME, &about) >= 0);
    SHOW(sched_rr_get_interval(0, &now));
    SHOW(syscall(423, 0, &later));
    about.modes = 0x8000;
    now = (struct timespec){ 5, 2000000000 };
    SHOW(clock_settime(CLOCK_REALTIME, &now));
    SHOW(clock_settime(CLOCK_MONOTONIC, &now));
    /* Not by the C library, which would make a right time of it. */
    SHOW(syscall(SYS_settimeofday, &(struct timeval){ 5, 5000000 }, 0));
}

static void sleeping(void)
{
    struct timespec little = { 0, 2000000 }, bad = { 0, 1000000000 }, begin, end;
    clock_gettime(CLOCK_MONOTONIC, &begin);
    SHOW(nanosleep(&little, 0));
    clock_gettime(CLOCK_MONOTONIC, &end);
    HOLDS((end.tv_sec - begin.tv_sec) * 1000000000LL + end.tv_nsec - begin.tv_nsec >= 2000000);
    SHOW(nanosleep(&bad, 0));
    SHOW(syscall(SYS_clock_nanosleep, CLOCK_MONOTONIC, TIMER_ABSTIME, &begin, 0));
    struct later later = { 0, 1000000 };
    SHOW(syscall(407, CLOCK_BOOTTIME, 0, &later, 0));
    SHOW(syscall(SYS_nanosleep, 8, 0));
}

static void timers(void)
{
    timer_t timer;
    struct sigevent notice = { .sigev_notify = SIGEV_SIGNAL, .sigev_signo = SIGUSR1, .sigev_value.sival_int = 4321 };
    struct itimerspec soon = { { 0, 2000000 }, { 0, 1000000 } }, old;
    struct later_two later = { { 0, 0 }, { 100, 5 } }, now;
    sigset_t set;
    siginfo_t info;
    sigemptyset(&set);
    sigaddset(&set, SIGUSR1);
    sigaddset(&set, SIGALRM);
    sigprocmask(SIG_BLOCK, &set, 0);
    SHOW(timer_create(CLOCK_MONOTONIC, &notice, &timer));
    SHOW(timer_settime(timer, 0, &soon, 0));
    SHOW(sigwaitinfo(&set, &info));
    printf("%d %d\n", info.si_code, info.si_value.sival_int);
    SHOW(timer_gettime(timer, &old));
    HOLDS(old.it_interval.tv_nsec == 2000000);
    int id;
    memcpy(&id, &timer, 4);
    SHOW(syscall(SYS_timer_create, CLOCK_REALTIME, 0, &id));
    SHOW(syscall(409, id, 0, &later, 0));
    SHOW(syscall(408, id, &now));
    HOLDS(now.next.seconds == 99);
    SHOW(syscall(SYS_timer_settime, id, 0, &soon, &old));
    HOLDS(old.it_value.tv_sec == 99);
    SHOW(syscall(SYS_timer_settime, id, 0, 0, 0));
    SHOW(syscall(SYS_timer_delete, id));
    SHOW(timer_delete(timer));

    int file = timerfd_create(CLOCK_MONOTONIC, TFD_CLOEXEC);
    unsigned long long rang;
    SHOW(timerfd_settime(file, 0, &soon, 0));
    SHOW(read(file, &rang, 8));
    SHOW(timerfd_gettime(file, &old));
    HOLDS(old.it_interval.tv_nsec == 2000000);
    SHOW(syscall(411, file, 0, &later, &now));
    HOLDS(now.often.nanoseconds == 2000000);
    SHOW(syscall(410, file, &now));
    HOLDS(now.next.seconds == 99);
    close(file);

    struct itimerval alarm_ = { { 0, 0 }, { 0, 2000 } }, before;
    SHOW(setitimer(ITIMER_REAL, &alarm_, 0));
    SHOW(sigwaitinfo(&set, &info));
    alarm_.it_value.tv_sec = 50;
    SHOW(setitimer(ITIMER_REAL, &alarm_, &before));
    printf("%ld\n", (long)before.it_value.tv_sec);
    SHOW(getitimer(ITIMER_REAL, &before));
    HOLDS(before.it_value.tv_sec == 50 || before.it_value.tv_sec == 49);
    SHOW(alarm(0) > 0);
}

/* A timer of a file takes no empty new value for the old one. */
static void without_a_new_time(void)
{
    int timer = timerfd_create(CLOCK_MONOTONIC, 0);
    SHOW(syscall(SYS_timerfd_settime, timer, 0, 0, 0));
    SHOW(syscall(SYS_timerfd_settime64, timer, 0, 0, 0));
    SHOW(syscall(SYS_timerfd_settime, -1, 0, 0, 0));
    close(timer);
}

int main(void)
{
    clocks();
    sleeping();
    timers();
    without_a_new_time();
    return 0;
}
