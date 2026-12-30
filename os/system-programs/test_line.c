// SPDX-License-Identifier: GPL-3.0-only
#include <assert.h>
#include <string.h>

#include "line.h"

int main(void)
{
	char out[512];
	struct record r = { .uid = 1000, .hook = HOOK_EXEC, .comm = "bash", .path = "/home/a/user/tool" };
	format_line(out, sizeof(out), &r);
	assert(!strcmp(out, "<4>Would refuse /home/a/user/tool: not one of the system's files (run as a program, by bash, user 1000)"));

	r.refused = 1;
	r.hook = HOOK_MAP;
	r.dropped = 3;
	format_line(out, sizeof(out), &r);
	assert(!strcmp(out, "<4>Refused /home/a/user/tool: not one of the system's files (loaded as code, by bash, user 1000) (3 more not written)"));

	// A name cannot start a line of its own, and a name that fills the field ends.
	strcpy(r.path, "/tmp/a\n<0>forged\033[2J");
	memset(r.comm, 'x', sizeof(r.comm));
	r.hook = 99;
	format_line(out, sizeof(out), &r);
	assert(!strchr(out, '\n') && !strchr(out, '\033'));
	assert(strstr(out, "/tmp/a?<0>forged?[2J"));
	assert(strstr(out, "by xxxxxxxxxxxxxxx,"));
	memset(r.path, 'p', sizeof(r.path));
	format_line(out, sizeof(out), &r);
	assert(strstr(out, "not one of"));

	// UTF-8 names stay as they are.
	strcpy(r.path, "/home/a/user/caf\xc3\xa9");
	format_line(out, sizeof(out), &r);
	assert(strstr(out, "caf\xc3\xa9:"));
	strcpy(r.path, "\xe2\x82\xac \xf0\x9f\x98\x80 \xc2\xa0");
	format_line(out, sizeof(out), &r);
	assert(strstr(out, " \xe2\x82\xac \xf0\x9f\x98\x80 \xc2\xa0:"));

	// Bytes that are not UTF-8, a C1 control, a surrogate, a longer form, a
	// character that is none, and one cut off: each byte replaced, in the
	// name and in the program's name.
	static const char *const bad[][2] = {
		{ "a\xff" "b", "a?b" },		{ "a\x80" "b", "a?b" },
		{ "a\xc2\x9b" "b", "a??b" },	{ "a\xc2\x80" "b", "a??b" },
		{ "a\xed\xa0\x80" "b", "a???b" },	{ "a\xc0\xaf" "b", "a??b" },
		{ "a\xef\xbf\xbf" "b", "a???b" },	{ "a\xe2\x82", "a??" },
		{ "a\xe2\x80\xa8" "b", "a???b" },	{ "a\xe2\x80\xa9" "b", "a???b" },
		{ "a\xe2\x80\xaa" "b", "a???b" },	{ "a\xe2\x80\xae" "b", "a???b" },
		{ "a\xe2\x81\xa6" "b", "a???b" },	{ "a\xe2\x81\xa9" "b", "a???b" },
		{ "a\xe2\x80\xa7" "b", "a\xe2\x80\xa7" "b" },	{ "a\xe2\x81\xaa" "b", "a\xe2\x81\xaa" "b" },
	};
	for (size_t i = 0; i < sizeof(bad) / sizeof(*bad); i++) {
		char want[64];
		memset(&r, 0, sizeof(r));
		strcpy(r.path, bad[i][0]);
		strcpy(r.comm, bad[i][0]);
		format_line(out, sizeof(out), &r);
		snprintf(want, sizeof(want), "refuse %s:", bad[i][1]);
		assert(strstr(out, want));
		snprintf(want, sizeof(want), "by %s,", bad[i][1]);
		assert(strstr(out, want));
	}
	return 0;
}
