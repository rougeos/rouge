# Only the system's programs outside a sandbox

Decision [D413](../../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md): a program that is not the system's runs in a sandbox or not at all. A downloaded AppImage or executable file does not start. How it is kept is [D438](../../decisions/D438-a-kernel-rule-of-ours-keeps-downloaded-programs-from-running.md): a small rule of ours that the unchanged kernel loads. Task T276. This page says what the rule promises, what it does not, and how to read and change it.

**The first version only writes down, on every image: nothing is refused yet.** It writes what it would refuse (the state "log"). Refusing comes back to the owner first (D438), after readings on real computers. The reason is graphics drivers: a driver that makes code at run time through a file or a memfd would be refused in the desktop's own programs.

## The rule

In pid 1's mount namespace, a file runs as a program, or is mapped as code, only if it is on the root file system or on `/etc`.

- The root file system is composefs: every file is checked against its digest. Drivers and the core apps of the image are on it.
- `/etc` is an overlay in memory over the image's own `/etc`. Only root writes it.
- In any other mount namespace everything runs as without the rule. Flatpak apps and containers are in their own.

It judges every user, root too.

## What "refuse" stops

Tried on the image (tests SP1 to SP6, `os/tests/system-programs-guest.py`): a copy of a program in `/tmp`, `/var/tmp`, `/dev/shm`, the runtime folder or the person's folder; the dynamic loader given a program; a preloaded library; a memfd; a file mapped as code, or mapped and then made into code; a script started by its path; a program started by the person's service manager.

## What it does not stop

- **Code given to the system's interpreters.** `sh script`, `python3 script`, text on standard input. Python can also run machine code it writes into memory. A compiler at run time (a JIT) needs anonymous memory, and it is allowed.
- **A sandbox made by hand.** `unshare -Urm`, `bwrap`, or a unit of the person's manager with `PrivateTmp=yes` make a mount namespace of their own, where nothing is judged. So this keeps a person from running a downloaded program by opening it, or by a pasted install script that just starts what it fetched. It is not a wall against someone who knows what to type, or against malware already running.
- **Our own hardened units** are in mount namespaces of their own and are not judged either: among the person's, `rouge-portal.service` and `rouge-apps.service`; among the system's, those with `ProtectSystem=` and the like. Nothing they run is checked.
- **Whoever is root** can remove the rule.
- **Writing over `/usr`** (`bootc usr-overlay`) puts the system's own programs on another file system. In "refuse" nothing would run.

The next stage, not built: the system marks the sandboxes it starts, and everything else is judged whatever namespace it is in. A trial showed that a control group cannot be the mark: Flatpak moves itself to a scope under the person's manager and loses it. The mark has to follow the process.

## The journal

One line for a file, with its name and folder, what was tried and by which program:

```
Would refuse /home/ana/files/tool: not one of the system's files (run as a program, by bash, user 1000)
```

In "refuse" it starts "Refused". The line has the file's name alone, without its folder, when the path is too long and when the file was mapped and then made into code.

A file is written once a minute for each way it was tried and each state. At most 30 lines at once, then one a second; the next line says how many were not written. Both limits are best effort: processors that meet at the same moment may write a line more.

Read it with `journalctl -u rouge-system-programs-journal`. The file's name is the person's and is in the system journal, which administrators read. A program in a person's encrypted folder is named in the machine's journal, on the machine's disk and outside that encryption, as other lines of a session already are.

A program cannot yet ask why something did not start. Files or the desktop telling the person is a later question for the desktop.

## The parts

| Part | What |
| --- | --- |
| `os/system-programs/rule.bpf.c` | The rule: a BPF security module on `bprm_check_security`, `mmap_file` and `file_mprotect`. Declared "Dual MIT/GPL", which the kernel requires of such a module: this one file is offered under MIT or GPL-2.0 (`NOTICE`, `COPYING`) |
| `rouge-system-programs.service` | Loads it early in the start, before anyone can sign in (`systemd-user-sessions.service`), pins it under `/sys/fs/bpf/rouge-system-programs/`, ends. About 100 ms (aarch64 VM), most of it processor time |
| A stop of that unit, a restart, a shut-down | Unpins: the rule is gone. A start loads it again, in the unit's state |
| `rouge-system-programs-journal.service` | Writes its lines. The rule does not depend on it. It starts at the end of the start (after `multi-user.target`): the journal's writer starts once the places it is locked out of are there, and lines from before wait in the kernel. About 1.2 MiB |
| `/usr/libexec/rouge-system-programs/rouge-system-programs mode [log\|refuse]` | Reads or changes the state, as root, until the next start |

The state at a start is the argument of `load` in the loader's unit.

If loading fails (a kernel without `BPF_LSM` or BTF, for example one swapped in with `swap-kernel`), the start goes on and the unit is failed. When the loader ran, one line in the journal begins `NOT ENFORCED`; when it did not (it could not be started, or was ended after 15 s), the failed unit is what says it.

One value the rule takes from the kernel is not in those types: `FMODE_BACKING`, a macro. A kernel update could move it with no build error, and the rule would then judge the wrong file under an overlay. After a kernel update, tests SP2 and SP3 are what checks it.

The kernel's types (`vmlinux.h`) are not in the repository. The element makes them in the build from the `vmlinux` of the kernel element it builds against, the same choice by `kernel` and `variant` as `rouge/system.bst`'s, so a new kernel builds the program again from its own types; the program is also relocated at load (CO-RE).
