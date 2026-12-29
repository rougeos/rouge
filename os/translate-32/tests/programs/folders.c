/* Folders: no entry is lost when a read fails, nothing is written beside the program's room, and a place
   in a folder leads back there on every file system. */
#include "show.h"
#include <dirent.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <sys/mman.h>
#include <sys/stat.h>

#define PAGE 4096

struct old_entry {
    unsigned long ino, off;
    unsigned short reclen;
    char name[];
};
struct new_entry {
    unsigned long long ino;
    long long off;
    unsigned short reclen;
    unsigned char type;
    char name[];
};

static void make(const char *folder, const char *kind, int count)
{
    mkdir(folder, 0700);
    for (int i = 0; i < count; i++) {
        char name[300];
        snprintf(name, sizeof name, "%s/%s-%02d", folder, kind, i);
        close(open(name, O_WRONLY | O_CREAT, 0600));
    }
}

/* Every name from here to the end, by the old request, and how it ended. */
static void rest_of(const char *what, int folder, unsigned room)
{
    char buffer[4096];
    long length;
    int count = 0;
    while ((length = syscall(SYS_getdents, folder, buffer, room)) > 0)
        for (long at = 0; at < length; count++) {
            struct old_entry *entry = (void *)(buffer + at);
            at += entry->reclen;
        }
    printf("%s: %d names more, then %s\n", what, count, length ? strerrorname_np(errno) : "the end");
}

static void old_request_that_fails(void)
{
    make("few", "file", 20);
    int folder = open("few", O_RDONLY | O_DIRECTORY);
    char *two = mmap(0, 2 * PAGE, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
    mprotect(two + PAGE, PAGE, PROT_NONE);
    SHOW(syscall(SYS_getdents, folder, two + PAGE, 4096));
    rest_of("after no room at all", folder, 4096);
    lseek(folder, 0, SEEK_SET);
    SHOW(syscall(SYS_getdents, folder, two + PAGE - 70, 4096));
    rest_of("after room for some", folder, 4096);
    lseek(folder, 0, SEEK_SET);
    SHOW(syscall(SYS_getdents, folder, two, 4));
    rest_of("with room for one at a time", folder, 24);
    lseek(folder, 0, SEEK_SET);
    rest_of("with the least room", folder, 16);
    close(folder);
}

/* Entries whose number on the disk does not fit 32 bits, beside ones that do. */
static void numbers_too_large(void)
{
    const char *where = getenv("LARGE_NUMBERS");
    if (!where) {
        puts("numbers too large: not here");
        return;
    }
    int folder = open(where, O_RDONLY | O_DIRECTORY);
    rest_of("large numbers", folder, 4096);
    rest_of("asked again", folder, 4096);
    char buffer[4096];
    lseek(folder, 0, SEEK_SET);
    int count = 0, large = 0;
    long length;
    while ((length = syscall(SYS_getdents64, folder, buffer, sizeof buffer)) > 0)
        for (long at = 0; at < length; count++) {
            struct new_entry *entry = (void *)(buffer + at);
            large += entry->ino > 0xffffffffULL;
            at += entry->reclen;
        }
    printf("by the new request: %d names\n", count);
    HOLDS(large > 0);
    close(folder);
}

/* Goes back to a place in the folder and finds the same name there. */
static void there_and_back(const char *what, const char *where)
{
    char buffer[64], name[256];
    int folder = open(where, O_RDONLY | O_DIRECTORY), fits = 1, count = 0, wrong = 0;
    long long place = 0, far = 0;
    /* One entry at a time, so that each place is one that the folder was left at. */
    long length;
    while ((length = syscall(SYS_getdents64, folder, buffer, 32)) > 0) {
        struct new_entry *entry = (void *)buffer;
        strcpy(name, entry->name);
        long long after = entry->off;
        fits &= after >= 0 && after <= INT_MAX;
        if (count == 3) {
            place = lseek(folder, 0, SEEK_CUR);
            far = after;
        }
        count++;
    }
    memset(buffer, 0, sizeof buffer);
    lseek(folder, place, SEEK_SET);
    syscall(SYS_getdents64, folder, buffer, 32);
    strcpy(name, ((struct new_entry *)buffer)->name);
    memset(buffer, 0, sizeof buffer);
    lseek(folder, far, SEEK_SET);
    syscall(SYS_getdents64, folder, buffer, 32);
    wrong = !*name || strcmp(name, ((struct new_entry *)buffer)->name);
    printf("%s: %d names, places fit 32 bits: %s, back at one: %s %s\n", what, count, fits ? "yes" : "no",
           wrong ? "ANOTHER NAME" : "the same", name);
    lseek(folder, 0, SEEK_SET);
    NUMBER("names from the start again", ({ int n = 0; while (syscall(SYS_getdents64, folder, buffer, 32) > 0) n++; n; }));
    close(folder);
}

static void places(void)
{
    const char *short_places = getenv("SHORT_PLACES"), *below = getenv("BELOW_OVERLAY");
    make("hashed", "name", 9);
    there_and_back("here", "hashed");
    if (short_places)
        there_and_back("short places, after long ones", short_places);
    else
        puts("short places: not here");
    there_and_back("here again", "hashed");
    if (below)
        there_and_back("through an overlay", below);
    else
        puts("an overlay: not here");
}

static volatile int is_done;
static volatile unsigned short *length_of_first;

static void *changes_lengths(void *unused)
{
    /* To just before the end of what the kernel filled, so that the next head is half beyond it. */
    while (!is_done)
        *length_of_first = 64;
    return unused;
}

/* Another thread changes what the kernel wrote while it is looked at. */
static void changed_underneath(void)
{
    make("three", "n", 1);
    int folder = open("three", O_RDONLY | O_DIRECTORY), changed = 0;
    static unsigned char room[1024] __attribute__((aligned(8)));
    length_of_first = (void *)(room + 16);
    pthread_t other;
    pthread_create(&other, 0, changes_lengths, 0);
    for (int i = 0; i < 200000 && !changed; i++) {
        memset(room, 0x11, sizeof room);
        lseek(folder, 0, SEEK_SET);
        long length = syscall(SYS_getdents64, folder, room, 128);
        if (length <= 0)
            break;
        for (unsigned at = length; at < sizeof room; at++)
            changed |= room[at] != 0x11;
    }
    is_done = 1;
    pthread_join(other, 0);
    printf("beside the room: %s\n", changed ? "WRITTEN" : "untouched");
    close(folder);
}

int main(void)
{
    old_request_that_fails();
    numbers_too_large();
    places();
    changed_underneath();
    return 0;
}
