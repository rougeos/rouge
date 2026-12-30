# The translator for 32-bit programs

Games and old Windows programs bring 32-bit code. The processor runs it in a 64-bit process, but
the kernel's own door for 32-bit requests stays shut on Rouge: every sandbox refuses it, because it
is a second way into the kernel that hardly anybody looks after. This program stands in between. It
loads a 32-bit program into a 64-bit process, catches each request that the program makes of the
kernel, and makes the same request in its 64-bit form.

**State:** first version, x86_64 only, in the test image only, and off there until somebody starts
it for a trial (T2408). Nothing of what a sandbox allows is changed for it.

## The switch

```sh
systemctl start rouge-translate-32   # as root, in the test image
systemctl stop rouge-translate-32
```

Started, the kernel is told that 32-bit programs go through the translator, for the whole computer:
every app, containers, and programs outside sandboxes. Stopped, it is told so no longer: a sandbox
ends a 32-bit program at its first request again, and outside a sandbox the kernel serves it itself,
as it does today. Nothing starts the unit, and it cannot be enabled, so a restart leaves it off. It
refuses to start on an image that is not a test image. `os/tools/translate-32-off` checks every built
image for anything that would turn it on, and integrity test G40 sees the switch at work.

The element is `os/elements/rouge/translate-32.bst`, which `os/files/product-absent` keeps out of
every product image.

## What it is not

- **Not a wall.** It runs with the rights of the program that it runs, and has none of its own. What
  the program may do is decided by the sandbox around both. A fault in it hurts the program that uses
  it.
- **Not an emulator.** The program's instructions run as they are. Only its requests are translated.

## How it works

1. **The kernel starts it.** One registration (`registration`, for `binfmt_misc`) says that 32-bit
   programs go through this file. The kernel opens the file when it is registered, so it is there in
   every sandbox, although no app sees the file.
2. **It loads the program** into the lowest 4 GB, and its loader if it names one, at places chosen by
   chance (`program.rs`, `address_space.rs`). The stack holds what a 32-bit program expects there.
   The app brings its own 32-bit libraries.
3. **It asks the kernel to hand back** every request that does not come from its own code (Syscall
   User Dispatch, `border/start.rs`), and goes over to 32-bit code (`border/crossing.rs`).
4. **A request comes back as a signal** (`border/signal_entry.rs`). `requests/rows.rs` says what
   becomes of each number. Most C libraries take a shorter way, through the page that the kernel
   gives each program for this; the translator gives them its own (`vdso.rs`).
5. **Signals for the program** are given to it as a 32-bit kernel gives them (`signals.rs`).

## Rules

- **Every number has a row** in `requests/rows.rs`: the same, translated, or refused with the reason.
  `tests/requests.rs` holds the rows against the kernel's two lists.
- **Every structure is one table** in `layouts/`, and `tests/layouts.rs` has a C compiler check each
  field against the kernel's own description of it.
- **What is not known is refused, and said.** A number without a translation answers `ENOSYS`, an
  unknown device request `ENOTTY`. The journal gets one line for each, at most twenty a program, with
  the program's name and the number and nothing that it passed:
  `journalctl -t rouge-translate-32`.
- **Unsafe code is in `src/border` only,** and `tests/unsafe_only_here.rs` holds that.
- **Nothing here is copied from the kernel or from other translators.** The tests read the kernel's
  files where they lie; they are not in this folder.

## Parts

| Folder or file | What it does |
| --- | --- |
| `src/requests/` | One file a subject: files, sockets, devices, time and so on. `rows.rs` is the list |
| `src/layouts/` | The kernel's structures, each in the forms that are needed |
| `src/program.rs`, `src/elf.rs` | Loads a program and lays out its stack |
| `src/address_space.rs` | Which pages of the lowest 4 GB are used, and where new ones go |
| `src/signals/` | Handlers (`mod.rs`), a signal that arrives (`arrival.rs`), the frames of handlers (`frames.rs`), what is told of a signal (`told.rs`), and the loads of %gs and %fs that the processor refuses (`segment_load.rs`) |
| `src/segments.rs` | The three segments a thread may ask for, and which of them the two registers hold |
| `src/process.rs` | What is known of the process: its name, its file, its handlers |
| `src/journal.rs` | The lines for what is refused |
| `src/vdso.rs` | The page through which C libraries make requests and read the clock |
| `src/border/` | Memory of the program, the kernel, threads, and all assembly and unsafe code |
| `units/`, `switch` | The one switch: the unit and what it runs |

## Tests

```sh
cargo test                                      # what needs no 32-bit program
KERNEL_SOURCE=… KERNEL_HEADERS=… cargo test -- --include-ignored    # and against the kernel's files
tests/build.sh FOLDER                           # the 32-bit programs (CC32 and CC64 name compilers)
sudo REGISTER=1 tests/compare.sh FOLDER TRANSLATOR
sudo tests/refused.sh FOLDER TRANSLATOR
```

`runs` is also run with `personality` refused, as a Flatpak sandbox refuses it.

In an app's sandbox: the accounts test's part T32 runs one 32-bit program in a Flatpak app on a TEST
disk, with the switch off and on (TS1). `tests/sandbox.sh FOLDER` makes a tar with which the same part
also runs the test programs there, to be read and not judged (`TRANSLATE_32_TRIAL`).

`compare.sh` runs each program twice: as the kernel runs it, and through the translator under a
filter that ends whoever makes a 32-bit request. Both must show the same. A new translation gets a
line in one of `tests/programs/`. `anything.c` throws senseless values at
most numbers; its two lists say which it leaves out, and of which it compares only that they fail.
`options.c` reads and sets every option of the usual sockets by its number, but those that it names.

On the image's kernel, against the same programs run outside a sandbox by the kernel itself (2026-12-29):
as a user outside a sandbox 25 of 29 are the same, in a Flatpak sandbox 25 of 34. What differs there is
partly the sandbox (its process numbers, its devices, its network) and partly the list below. On the
hosted runner all are the same.

## Real programs

2026-12-29. 32-bit programs of Debian as a Flatpak runtime in the sandbox on the TEST image, against the
same programs run by the kernel on the hosted runner: all the same output, byte for byte. Seconds, kernel
and translated, which run on different computers (`tests/real/tools-sandbox.sh`; `tools.sh` compares on
one computer, and there they are within a third of each other).

| Case | Kernel | Translated |
| --- | --- | --- |
| shell with pipes | 0.8 | 1.3 |
| xz, threads | 15.6 | 17.8 |
| zstd, threads | 4.3 | 5.0 |
| pigz | 0.3 | 0.4 |
| lame | 0.4 | 0.4 |
| ffmpeg, a short clip | 2.7 | 2.9 |
| python, threads and processes | 1.0 | 1.3 |
| perl | 0.2 | 0.2 |
| Python's own tests, 7,692 of them | 86 | 87 |

Python's tests failed in the same five files on both. Some single tests answer otherwise: the image's
kernel lacks protocols, and the virtual machine has other groups and no network.

Wine 32-bit (`org.winehq.Wine//stable-25.08`, `tests/real/wine.sh`), translated in the sandbox: its
console programs and 7-Zip give the same files as natively, in up to 2.5 times the time (wineboot 8 to
14 s, natively 5 to 8 s); Notepad, winecfg, 7-Zip's file manager and Notepad++ show their windows.

## Known limits

What a program can notice. Refused things are in `requests/rows.rs` with their reasons, and the first
four are the ones worth knowing.

- **Refused:** debuggers (`ptrace`), a program's own filter for requests, `io_uring`, and the
  kernel's asynchronous reading. Programs have ways without the last two.
- **Not translated:** `userfaultfd`. Wine asks for it and does without.
- **Wine's default branch** runs a 32-bit Windows program from a 64-bit program, which makes a 32-bit
  request by itself. The sandbox's filter ends it: the translator is not asked. Its `stable-25.08`
  branch, whose programs are 32-bit, runs.
- **Signals that arrive in the same instant:** when one of SIGSEGV, SIGBUS or SIGSYS is sent to a thread
  while another signal is on its way to it, a handler may run although the other one holds it back, or
  one of them may come twice.
- **Ranges that run past 4 GB:** `mprotect`, `madvise` and the like change what lies below it before
  they answer with an error, where a 32-bit kernel changes nothing.
- **Robust locks at the end of a program:** `exit_group` lets go of the other threads' locks while those
  threads still run.
- **Refused or wrong, and rare:** `SS_AUTODISARM`; an old Intel graphics mapping
  (`DRM_IOCTL_I915_GEM_MMAP`) can answer an address above 4 GB; `DRM_IOCTL_MODE_GETFB2` tells the
  modifiers at the wrong place; the lists that go with `SIOCETHTOOL`'s classification rules; reading
  XFS's quota statistics (`Q_XGETQSTAT`); control data of a socket that carries the sender's process
  file (`SO_PASSPIDFD`) beside passed files; `get_thread_area` for %fs while %gs holds a segment too.
- **Its own file** is not found through a link of the program's own that leads to `/proc/self/exe`, nor
  by requests other than opening, looking, asking and reading the link.
- **Set-user-ID and set-group-ID** programs run with the caller's rights while the switch is on.
- **Refused too:** the first, shorter forms of what shared memory, semaphores and queues of messages
  tell and take (`ipc` without `IPC_64`), but for the limits of shared memory. C libraries of the last
  twenty years use the later ones.
- **Another program's file:** `/proc/NUMBER/exe` of another 32-bit process names the translator. A
  program's own link names its own file, opened or asked about by any of its names.
- **A program's own file that was renamed, removed or replaced** while it runs is not found through
  that link any more, where the kernel would still find it. No other file is given for it.
- **Places in folders:** ext4's long ones are shortened for the last 1,024 folders that were read.
- **16-bit programs** (Windows 3, under Wine) are not supported and were not tried.
- **Locks shared between programs:** when a program holds one and is ended with force, or becomes
  another program, the kernel does not let go of it for the others. An orderly end does.
- **Devices:** sound without a sound server (ALSA), cameras (V4L2), raw USB, the sizes of raw disks and
  the older wireless and routing requests are refused. Graphics (DRM), controllers, `ntsync` and
  terminals are translated. Nvidia's own requests are passed on where their form is the same in both
  sizes, and were not tried.
- **%gs and %fs**: a program that reads one sees another number than it would natively. Given back to
  the register it means the same segment: the processor takes the base away as it loads it, and the next
  use of it faults and gets the base back. An offset from such a register that also points at memory
  without the base (more than 64 KB up, or more than 16 MB down) does not fault, and reaches the wrong
  memory. A segment's length is told but not held.
- **A sent SIGSEGV, SIGBUS or SIGSYS** that the program holds back is kept by the translator, for the
  thread that the kernel gave it to: `sigpending` and waiting for it see it, and so does a wait with
  a set of its own (`sigsuspend`, `ppoll`), `signalfd` does not.
- **Becoming another program** with one of those three ignored ignores it for the whole process
  while the request lasts: another thread that makes a request at that moment with SIGSYS ignored,
  or faults with SIGSEGV ignored, ends the program.
- **A wait with a set of its own** that another signal of those three ends although the program
  does not see it: `epoll_pwait` with a time limit answers `EINTR` then; the others go on waiting.
- **Stopping after each instruction** (the trap flag) stops in the program's code, and not in the
  page that stands in for the kernel's.
- **A sent SIGSYS** that is already waiting when the kernel hands a request back takes that signal's
  place, and the request is lost. Where the kernel's 32-bit side is off, `int $0x80` is handed back
  as a bad instruction, not as SIGSYS, and only the rarer ways to make a request are left.
- **Files larger than 2 GB** open always, also for a program that did not say it can hold them.
- **Another error** may be told first when several things are wrong at once.
- **A program started from an open file** that is marked to close then finds that file open.
- **The highest 16 MB** of the 4 GB stay free, and a stack grows to 64 MB at most.
- **In a Flatpak sandbox** its filter refuses `personality` and `modify_ldt`. A program that asks for
  segments of its own with `modify_ldt` gets `EPERM`.
- **Old programs whose file says nothing of its stack** may run code from whatever they may read, as on
  the kernel alone. Where the kernel may not be told so (a sandbox), the translator adds the permission
  itself, to what the program maps, protects, attaches and grows its heap by.
- **It needs** a kernel with Syscall User Dispatch, and a processor that lets programs set the base of
  a segment (FSGSBASE). Without them it says so and ends.
