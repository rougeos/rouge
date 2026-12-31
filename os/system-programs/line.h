// SPDX-License-Identifier: GPL-3.0-only
// The journal's line for one record. A file's name is the person's: every
// byte that is not part of printable UTF-8 text is replaced, so that no name
// can add a line of its own, move the cursor, or make journalctl show the
// whole line as "[blob data]".
#ifndef LINE_H
#define LINE_H

#include <stdio.h>
#include <string.h>

#include "record.h"

// How many bytes the printable character at `s` takes; 0 when there is none
// there: a control character (C0, DEL, C1), bytes that are not UTF-8, or a
// character that is none (what systemd's journal calls unprintable).
static inline size_t printable(const unsigned char *s, size_t left)
{
	unsigned int c = s[0], least;
	size_t n;
	if (c < 0x80)
		return c >= 0x20 && c != 0x7f;
	if (c >= 0xc2 && c <= 0xdf)
		n = 2, least = 0xa0, c &= 0x1f;
	else if (c >= 0xe0 && c <= 0xef)
		n = 3, least = 0x800, c &= 0x0f;
	else if (c >= 0xf0 && c <= 0xf4)
		n = 4, least = 0x10000, c &= 0x07;
	else
		return 0;
	if (n > left)
		return 0;
	for (size_t i = 1; i < n; i++) {
		if ((s[i] & 0xc0) != 0x80)
			return 0;
		c = c << 6 | (s[i] & 0x3f);
	}
	// `least` leaves out longer forms and, for two bytes, C1. The line and
	// paragraph ends and the marks that turn the direction of text are left
	// out too: a name could make the line read as another.
	if ((c >= 0x2028 && c <= 0x202e) || (c >= 0x2066 && c <= 0x2069) ||
	    c < least || c > 0x10ffff || (c >= 0xd800 && c <= 0xdfff) ||
	    (c >= 0xfdd0 && c <= 0xfdef) || (c & 0xfffe) == 0xfffe)
		return 0;
	return n;
}

// Copies `in`, a field of `len` bytes that may lack its end, to `out`, of the
// same size: what is not printable becomes '?', a byte each.
static inline void clean(char *out, const char *in, size_t len)
{
	size_t end = strnlen(in, len - 1), i = 0;
	while (i < end) {
		size_t n = printable((const unsigned char *)in + i, end - i);
		if (n)
			memcpy(out + i, in + i, n);
		else
			out[i] = '?', n = 1;
		i += n;
	}
	out[end] = 0;
}

// "<4>" is the journal's priority "warning" (sd-daemon(3)).
static inline int format_line(char *out, size_t len, const struct record *r)
{
	static const char *const what[] = { "run as a program", "loaded as code", "made into code" };
	char path[PATH_LEN], comm[COMM_LEN], more[48] = "";
	clean(path, r->path, sizeof(path));
	clean(comm, r->comm, sizeof(comm));
	if (r->dropped)
		snprintf(more, sizeof(more), " (%u more not written)", r->dropped);
	return snprintf(out, len, "<4>%s %s: not one of the system's files (%s, by %s, user %u)%s",
			r->refused ? "Refused" : "Would refuse", path,
			r->hook <= HOOK_PROTECT ? what[r->hook] : "?", comm, r->uid, more);
}

#endif
