// SPDX-License-Identifier: GPL-3.0-only
// What the rule (rule.bpf.c) hands to the program that writes the journal.
#ifndef RECORD_H
#define RECORD_H

enum hook { HOOK_EXEC, HOOK_MAP, HOOK_PROTECT };

#define PATH_LEN 256
#define COMM_LEN 16

struct record {
	unsigned int uid;
	unsigned int hook;    // enum hook
	unsigned int refused; // 0: log only
	unsigned int dropped; // lines the rate limit dropped since the last one
	char comm[COMM_LEN];  // the program that asked
	char path[PATH_LEN];  // the file, as the asking program sees it
};

struct settings {
	unsigned int refuse; // 0: log, 1: refuse
};

#endif
