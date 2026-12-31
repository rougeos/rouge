// SPDX-License-Identifier: MIT OR GPL-2.0-only
//
// Outside a sandbox only files of the verified system run, as programs or as
// mapped code (decision D413; task T276; os/docs/system-programs.md).
//
// "The system's files" are those on the root file system (composefs, every
// file checked against its digest) and those on /etc (an overlay in memory
// over the image's own /etc, written by root only). "Outside a sandbox" is
// pid 1's mount namespace: in any other one, everything runs.
//
// This one file is offered under either of two licences, the MIT licence
// (LICENSE-MIT) or the GNU General Public License, version 2 (COPYING), at the
// choice of whoever takes it (D438; NOTICE). The rest of this folder is
// GPL-3.0-only. The licence string below is what the kernel asks of a security
// module in BPF (license_is_gpl_compatible, checked by bpf_lsm_verify_prog).
// The three headers from libbpf are under LGPL-2.1 or BSD-2-Clause.
#include "vmlinux.h"
#include <bpf/bpf_core_read.h>
#include <bpf/bpf_helpers.h>
#include <bpf/bpf_tracing.h>

#include "record.h"

char LICENSE[] SEC("license") = "Dual MIT/GPL";

// The kernel's own "path of this file" for a security module; the older
// helper (bpf_d_path) is not allowed in file_mprotect.
extern int bpf_path_d_path(const struct path *path, char *buf, size_t size) __ksym;

#define EACCES 13
#define PROT_EXEC 4
#define VM_EXEC 4
// A file the kernel opened for itself on a lower layer of an overlay.
// A macro, so not in BTF: SP2 and SP3 check it after a kernel update.
#define FMODE_BACKING (1 << 24)
#define TMPFS_MAGIC 0x01021994
#define HUGETLBFS_MAGIC 0x958458f6
#define SB_KERNMOUNT (1 << 22)
#define S_IFMT 00170000
#define S_IFCHR 0020000
#define NSEC 1000000000ULL
// One line a file, hook and state in this long, and at most BURST lines at once,
// then one a second.
#define AGAIN (60 * NSEC)
#define BURST 30

// Set by the loader before the programs are loaded (kernel dev_t:
// major << 20 | minor). Read-only afterwards.
const volatile __u32 root_dev = 0;
const volatile __u32 etc_dev = 0;
const volatile __u32 system_mnt_ns = 0;

struct {
	__uint(type, BPF_MAP_TYPE_ARRAY);
	__uint(max_entries, 1);
	__type(key, __u32);
	__type(value, struct settings);
} settings SEC(".maps");

struct seen_key {
	__u64 ino;
	__u32 dev;
	__u32 hook;
};

struct {
	__uint(type, BPF_MAP_TYPE_LRU_HASH);
	__uint(max_entries, 1024);
	__type(key, struct seen_key);
	__type(value, __u64);
} seen SEC(".maps");

struct {
	__uint(type, BPF_MAP_TYPE_RINGBUF);
	__uint(max_entries, 64 * 1024);
} lines SEC(".maps");

// The rate limit, best effort and without a lock. Two processors at once may
// both take the last token: a line more is of no consequence, and the count,
// signed, goes below zero.
__u64 filled_at = 0;
__s32 tokens = BURST;
__u32 dropped = 0;

// `file` is the one the hook was given, and `dentry` the one the program
// used: for a backing file they are not the same file.
static __always_inline void report(struct file *file, struct dentry *dentry, int backing,
				   __u32 hook, __u32 refused)
{
	struct seen_key key = {
		.ino = BPF_CORE_READ(dentry, d_inode, i_ino),
		.dev = BPF_CORE_READ(dentry, d_sb, s_dev),
		// A change of state writes each file anew.
		.hook = hook | refused << 8,
	};
	__u64 now = bpf_ktime_get_ns();
	__u64 *last = bpf_map_lookup_elem(&seen, &key);
	// Another processor's time may be later than this one's: only a later
	// `now` counts as time gone by.
	if (last && (now <= *last || now - *last < AGAIN))
		return;

	__u64 then = filled_at;
	__u64 more = now > then ? (now - then) / NSEC : 0;
	if (more) {
		__u64 have = tokens > 0 ? tokens : 0;
		tokens = have + more > BURST ? BURST : have + more;
		filled_at = now;
	}
	if (tokens <= 0) {
		__sync_fetch_and_add(&dropped, 1);
		return;
	}

	struct record *r = bpf_ringbuf_reserve(&lines, sizeof(*r), 0);
	if (!r) {
		__sync_fetch_and_add(&dropped, 1);
		return;
	}
	__sync_fetch_and_add(&tokens, -1);
	bpf_map_update_elem(&seen, &key, &now, BPF_ANY);
	r->uid = (__u32)bpf_get_current_uid_gid();
	r->hook = hook;
	r->refused = refused;
	r->dropped = __sync_lock_test_and_set(&dropped, 0);
	bpf_get_current_comm(r->comm, sizeof(r->comm));
	// The file's own name alone when the path is too long for the record,
	// and for a backing file, whose user's path the kernel's helper does
	// not take.
	if (backing || bpf_path_d_path(&file->f_path, r->path, sizeof(r->path)) < 0) {
		const unsigned char *name = BPF_CORE_READ(dentry, d_name.name);
		bpf_probe_read_kernel_str(r->path, sizeof(r->path), name);
	}
	bpf_ringbuf_submit(r, 0);
}

// Anonymous memory that the kernel hands to the hooks as a file: shared
// anonymous memory (a tmpfs file named "dev/zero", a name no program can
// give a file of its own), anonymous huge pages ("anon_hugepage" on the
// kernel's own hugetlbfs; a memfd's name there begins "memfd:") and a
// private mapping of the device /dev/zero.
static __always_inline int is_anonymous(struct file *file)
{
	struct inode *inode = BPF_CORE_READ(file, f_inode);
	umode_t mode = BPF_CORE_READ(inode, i_mode);
	if ((mode & S_IFMT) == S_IFCHR)
		return BPF_CORE_READ(inode, i_rdev) == ((1 << 20) | 5);
	unsigned long magic = BPF_CORE_READ(inode, i_sb, s_magic);
	char name[16] = {};
	const unsigned char *p = BPF_CORE_READ(file, f_path.dentry, d_name.name);
	bpf_probe_read_kernel_str(name, sizeof(name), p);
	if (magic == TMPFS_MAGIC)
		return !__builtin_memcmp(name, "dev/zero", sizeof("dev/zero"));
	if (magic == HUGETLBFS_MAGIC && (BPF_CORE_READ(inode, i_sb, s_flags) & SB_KERNMOUNT))
		return !__builtin_memcmp(name, "anon_hugepage", sizeof("anon_hugepage"));
	return 0;
}

// `dentry` is the one the program used, `backing` whether `file` is another
// (see system_protect).
static __always_inline int judge(struct file *file, struct dentry *dentry, int backing, __u32 hook)
{
	__u32 dev = BPF_CORE_READ(dentry, d_sb, s_dev);
	if (dev == root_dev || dev == etc_dev)
		return 0;
	struct task_struct *task = bpf_get_current_task_btf();
	// A task on its way out has no namespaces: nothing to judge.
	__u32 ns = BPF_CORE_READ(task, nsproxy, mnt_ns, ns.inum);
	if (ns != system_mnt_ns)
		return 0;
	if (!backing && is_anonymous(file))
		return 0;

	__u32 zero = 0;
	struct settings *s = bpf_map_lookup_elem(&settings, &zero);
	__u32 refuse = s && s->refuse;
	report(file, dentry, backing, hook, refuse);
	return refuse ? -EACCES : 0;
}

// A program, a script started by its path, and each interpreter of it.
SEC("lsm/bprm_check_security")
int BPF_PROG(system_exec, struct linux_binprm *bprm, int ret)
{
	if (ret)
		return ret;
	struct file *file = bprm->file;
	return judge(file, BPF_CORE_READ(file, f_path.dentry), 0, HOOK_EXEC);
}

// A file mapped as code: a library, a preload, the loader given a program.
// The kernel asks here with the file the program used, before an overlay
// puts the lower layer's file in its place: nothing to look behind.
SEC("lsm/mmap_file")
int BPF_PROG(system_map, struct file *file, unsigned long reqprot, unsigned long prot,
	     unsigned long flags, int ret)
{
	if (ret)
		return ret;
	if (!file || !(prot & PROT_EXEC))
		return 0;
	return judge(file, BPF_CORE_READ(file, f_path.dentry), 0, HOOK_MAP);
}

// A file mapped as data and then made into code.
SEC("lsm/file_mprotect")
int BPF_PROG(system_protect, struct vm_area_struct *vma, unsigned long reqprot, unsigned long prot,
	     int ret)
{
	if (ret)
		return ret;
	if (!(prot & PROT_EXEC) || (vma->vm_flags & VM_EXEC))
		return 0;
	struct file *file = vma->vm_file;
	if (!file)
		return 0;
	// Under an overlay, the file of a mapping (vma->vm_file) is a backing
	// file: the one on the lower layer, on that layer's file system
	// (backing_file_mmap, vma_set_file). What counts is the file the
	// program used, which it keeps.
	int backing = !!(BPF_CORE_READ(file, f_mode) & FMODE_BACKING);
	struct dentry *dentry = backing ? BPF_CORE_READ((struct backing_file *)file, user_path.dentry)
					: BPF_CORE_READ(file, f_path.dentry);
	return judge(file, dentry, backing, HOOK_PROTECT);
}
