// SPDX-License-Identifier: GPL-3.0-only
//
// rouge-system-programs: loads the rule of rule.bpf.c and keeps it in the
// kernel, writes what it says to the journal, and changes its state.
//
//   rouge-system-programs load log|refuse   load, attach, pin, and end
//   rouge-system-programs unload            unpin: the rule is gone
//   rouge-system-programs journal           write the rule's lines, for ever
//   rouge-system-programs mode [log|refuse] read or change the state
#include <errno.h>
#include <fcntl.h>
#include <libgen.h>
#include <limits.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include <unistd.h>

#include <bpf/bpf.h>
#include <bpf/libbpf.h>

#include "line.h"
#include "record.h"
#include "rule.skel.h"

#define PINS "/sys/fs/bpf/rouge-system-programs"

static char why[256] = "unknown";

// libbpf's own messages are many; the first warning is the reason given.
static int keep_first(enum libbpf_print_level level, const char *fmt, va_list args)
{
	if (level == LIBBPF_WARN && !strcmp(why, "unknown")) {
		vsnprintf(why, sizeof(why), fmt, args);
		why[strcspn(why, "\n")] = 0;
	}
	return 0;
}

// The device of the file system that holds the folder `at`, in the kernel's
// form; 0 when it cannot be asked. A folder, not a file: an overlay gives a
// folder its own number, and a file that of its layer unless all layers are
// one file system (ovl_map_dev_ino).
static unsigned int folder_dev(const char *at)
{
	struct stat st;
	if (stat(at, &st))
		return 0;
	return (major(st.st_dev) << 20) | minor(st.st_dev);
}

static int not_loaded(const char *what)
{
	fprintf(stderr, "<3>NOT ENFORCED: the rule on programs from outside the system did not load (%s: %s). "
			"Programs run from anywhere, as without it.\n",
		what, why);
	return 1;
}

static int pin(struct bpf_link *link, const char *name)
{
	char path[256];
	snprintf(path, sizeof(path), PINS "/%s", name);
	return bpf_link__pin(link, path);
}

static int pin_map(struct bpf_map *map, const char *name)
{
	char path[256];
	snprintf(path, sizeof(path), PINS "/%s", name);
	return bpf_map__pin(map, path);
}

static const char *const pins[] = { "exec", "map", "protect", "settings", "lines" };
#define PIN_COUNT (sizeof(pins) / sizeof(*pins))

static int is_loaded(void)
{
	char path[256];
	for (size_t i = 0; i < PIN_COUNT; i++) {
		snprintf(path, sizeof(path), PINS "/%s", pins[i]);
		if (access(path, F_OK))
			return 0;
	}
	return 1;
}

// Takes away what is pinned, whole or in part. 0 when nothing is left.
static int unpin(void)
{
	char path[256];
	for (size_t i = 0; i < PIN_COUNT; i++) {
		snprintf(path, sizeof(path), PINS "/%s", pins[i]);
		unlink(path);
	}
	return rmdir(PINS) && errno != ENOENT ? -1 : 0;
}

static int unload(void)
{
	if (unpin()) {
		fprintf(stderr, "<3>the rule on programs from outside the system could not be unloaded (%s)\n", strerror(errno));
		return 1;
	}
	puts("unloaded: programs run from anywhere");
	return 0;
}

static int set_state(int fd, int refuse)
{
	unsigned int zero = 0;
	struct settings s = { .refuse = refuse };
	return bpf_map_update_elem(fd, &zero, &s, 0);
}

// "log" or "refuse"; NULL when the pinned state cannot be read.
static const char *state(void)
{
	unsigned int zero = 0;
	struct settings s;
	int fd = bpf_obj_get(PINS "/settings");
	if (fd < 0)
		return NULL;
	int err = bpf_map_lookup_elem(fd, &zero, &s);
	close(fd);
	return err ? NULL : s.refuse ? "refuse" : "log";
}

static int load(int refuse)
{
	struct stat ns;
	char self[PATH_MAX] = "";

	if (is_loaded()) {
		const char *now = state();
		printf("the rule is already loaded, in the state %s\n", now ? now : "that cannot be read");
		return 0;
	}
	// What a load that was killed left.
	unpin();
	unsigned int root = folder_dev("/proc/1/root/"), etc = folder_dev("/proc/1/root/etc");
	if (!root || !etc || stat("/proc/1/ns/mnt", &ns) ||
	    readlink("/proc/self/exe", self, sizeof(self) - 1) < 0) {
		snprintf(why, sizeof(why), "%s", strerror(errno));
		return not_loaded("reading the system's mounts");
	}
	// This program is one of the system's: if the root's device is not
	// where it lives, the rule would refuse everything.
	if (folder_dev(dirname(self)) != root) {
		snprintf(why, sizeof(why), "this program is not on the root's file system");
		return not_loaded("checking the root");
	}

	libbpf_set_print(keep_first);
	struct rule_bpf *rule = rule_bpf__open();
	if (!rule) {
		snprintf(why, sizeof(why), "%s", strerror(errno));
		return not_loaded("opening");
	}
	rule->rodata->root_dev = root;
	rule->rodata->etc_dev = etc;
	rule->rodata->system_mnt_ns = ns.st_ino;
	if (rule_bpf__load(rule))
		return not_loaded("loading");
	// The state is "log" (the map's zero) until all is in place: a load
	// that fails halfway refuses nothing.
	if (rule_bpf__attach(rule))
		return not_loaded("attaching");
	// A folder that is there now is someone else's: left alone.
	if (mkdir(PINS, 0700)) {
		snprintf(why, sizeof(why), "%s", strerror(errno));
		return not_loaded("pinning");
	}
	if (pin_map(rule->maps.settings, "settings") || pin_map(rule->maps.lines, "lines") ||
	    pin(rule->links.system_exec, "exec") || pin(rule->links.system_map, "map") ||
	    pin(rule->links.system_protect, "protect") ||
	    set_state(bpf_map__fd(rule->maps.settings), refuse)) {
		snprintf(why, sizeof(why), "%s", strerror(errno));
		unpin();
		return not_loaded("pinning");
	}
	printf("loaded, %s: outside a sandbox, a file that is not the system's %s\n",
	       refuse ? "refusing" : "log only", refuse ? "does not run" : "is written here and still runs");
	rule_bpf__destroy(rule);
	return 0;
}

static int write_line(void *ctx, void *data, size_t size)
{
	char out[512];
	(void)ctx;
	if (size >= sizeof(struct record)) {
		format_line(out, sizeof(out), data);
		// A line that cannot be written ends the program: Restart= opens
		// the journal anew.
		if (puts(out) < 0 || fflush(stdout))
			return -EIO;
	}
	return 0;
}

static int journal(void)
{
	int fd = bpf_obj_get(PINS "/lines");
	if (fd < 0) {
		fprintf(stderr, "<3>no rule is loaded (%s)\n", strerror(errno));
		return 1;
	}
	struct ring_buffer *ring = ring_buffer__new(fd, write_line, NULL, NULL);
	if (!ring) {
		fprintf(stderr, "<3>the rule's lines cannot be read (%s)\n", strerror(errno));
		return 1;
	}
	for (;;) {
		int n = ring_buffer__poll(ring, -1);
		if (n < 0 && n != -EINTR) {
			fprintf(stderr, "<3>the rule's lines cannot be read (%s)\n", strerror(-n));
			return 1;
		}
	}
}

static int mode(const char *want)
{
	int fd = bpf_obj_get(PINS "/settings");
	if (fd < 0) {
		fprintf(stderr, "no rule is loaded (%s)\n", strerror(errno));
		return 1;
	}
	if (want && set_state(fd, !strcmp(want, "refuse"))) {
		fprintf(stderr, "the state cannot be changed (%s)\n", strerror(errno));
		return 1;
	}
	close(fd);
	const char *now = state();
	if (!now) {
		fprintf(stderr, "the state cannot be read (%s)\n", strerror(errno));
		return 1;
	}
	puts(now);
	return 0;
}

static int is_state(const char *s)
{
	return !strcmp(s, "log") || !strcmp(s, "refuse");
}

int main(int argc, char **argv)
{
	if (argc == 3 && !strcmp(argv[1], "load") && is_state(argv[2]))
		return load(!strcmp(argv[2], "refuse"));
	if (argc == 2 && !strcmp(argv[1], "unload"))
		return unload();
	if (argc == 2 && !strcmp(argv[1], "journal"))
		return journal();
	if (argc == 2 && !strcmp(argv[1], "mode"))
		return mode(NULL);
	if (argc == 3 && !strcmp(argv[1], "mode") && is_state(argv[2]))
		return mode(argv[2]);
	fprintf(stderr, "usage: rouge-system-programs load log|refuse | unload | journal | mode [log|refuse]\n");
	return 2;
}
