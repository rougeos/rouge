# rouge-apps

The App Store's service: what is installed, what an app of a source is, and a source's catalogue. How to call it is in [os/docs/apps-service.md](../../docs/apps-service.md); the names and types are in [com.rougeos.Apps.varlink](com.rougeos.Apps.varlink). Task T807.

It runs as the person, in their own service manager, and starts at the first call on `$XDG_RUNTIME_DIR/rouge-apps/apps`. In this half nothing it does changes an app.

## How it is made

| File | What is in it |
| --- | --- |
| `src/main.rs` | the socket, who may call, and the answers to a `Refresh` |
| `src/worker.rs` | the process of its own that answers each call, and its time limits |
| `src/wire.rs` | the calls and answers, held to the interface file by a test |
| `src/apps.rs` | List, Look, Access and Refresh |
| `src/flatpak.rs` | the thirty or so functions of Flatpak's library it uses, and all the `unsafe` code that goes with them |
| `src/sources.rs` | the sources the image names, and whether the account still checks them |
| `src/refresh.rs` | one refresh at a time, shared by its callers |
| `src/failure.rs` | what a failure of the library's means to the caller |
| `src/permissions.rs` | what an app gets and what it is refused, one by one, from what the library says |
| `src/rules.rs` | the question of what an app gets, asked of a second unit: both ends |
| `src/landlock.rs` | how that unit closes the person's files to itself |
| `src/names.rs`, `src/bin/names.rs` | an app's name and version out of a source's catalogue, read in a process of its own |

**Each call is answered in a process of its own**: the same program, started for one call and ended after it. Flatpak's library looks at a request to stop only when bytes come, so a call to a silent source cannot be stopped from inside: it tries six times, a minute each (`common/flatpak-utils-http.c`). A process can be ended on time. The service itself only checks callers, reads calls and sends answers.

**What an app gets is asked of a second unit**, `rouge-apps-rules`: the same program, with one question on its standard input. Flatpak's library takes the image's rules only from files that are root's. In a person's unit with `ProtectSystem=` and its like no file is root's (`os/docs/service.md`, "The per-user unit"), and the service must keep those, since it reads what a source sends. So the second unit has none of them, and no network either. Before it reads the question it closes every file to itself but the rules, with Landlock.

Flatpak's functions are declared by hand. The published bindings (`libflatpak` 0.7.0, MIT) bring about 44 crates and stop at Flatpak 1.11, so they lack the call of ours that says what an app gets (T782).

## Threat list

- **Who can reach the socket.** The person's own programs: the folder is 0700 and the socket 0600. A Flatpak app does not see it. One that was given the folder is refused by `rouge-peer`'s check, before anything it sent is read.
- **What it can do that its caller cannot.** Nothing. It runs as the person, and any unsandboxed program of theirs can write the same Flatpak folder and ask the same sources. That is why only those programs may call. A sandboxed App Store gets its own line later, with its own reading (T516).
- **What a caller controls.** One message of at most 4,096 bytes, parsed straight into its type. An app's id and a source's name are held to Flatpak's own rules before they are used, and a source must be one the image names. No address, path or option can be given.
- **What a source controls.**
  - Its list and its catalogue. Both are signed, and Flatpak's library checks them. The service asks only a source whose checks are still on in the account; for one of ours, only at the image's address and with the image's keys (D406).
  - What Flatpak's library reads before a signature is checked: the answers of its server, over HTTPS.
  - The catalogue's texts, which strangers wrote. They are read by `rouge-apps-names`, a separate process that can only read its input and write its output (seccomp), with a limit on its memory (16 MB, a resource limit). It answers a list in JSON, one entry for each build, of which the service reads 64 KiB. Of each text in it the service gives on one line of at most 200 characters, without control characters and without those that turn the text around or are not seen. The App Store still shows it as text and nothing else.
  - An app's own file of what it asks for, at most 64 KiB and 500 things. The service itself reads one line of it, the runtime's name. The rest is read by `rouge-apps-rules`, below.
- **`rouge-apps-rules`.** It reads a stranger's text outside the mounts that shut in the service.
  - It takes a question only from the person's own unsandboxed programs, by the same check, before it reads anything of it.
  - It can open for reading `/usr`, the system's and the account's overrides and the grants, and nothing else: not the person's files, not another account's. It cannot open, make, take away or change any other file, start a program or make a connection (Landlock).
  - Landlock does not look at a change of a file's mode, times or attributes, and the process is the person's. The unit's filter of system calls closes those, and the person's shared memory, message queues and keys.
  - What stays possible for it: to learn that a name exists, and what the kernel says of it without opening it (size, times, attributes, where a link leads).
  - If the kernel cannot do that, it ends without an answer.
  - An override that is there and that it cannot open, a link out of its folder for one, gives `rules-not-readable`. Flatpak's library would pass over it in silence, and the answer would be wrong.
  - One process for each question, ended after 20 seconds at the most.
  - A person's program can ask it directly. It then learns what `flatpak info` tells it too.
- **Time.** A call's process is ended after 28 seconds. A refresh's is ended after two minutes without a byte from the source, and after an hour in all. The caller then gets `Offline` or `SourceDown`; for a List or an Access, which ask no source, `Failed`.
- **What a call's process gets.** The call, after its caller was checked and it was parsed, and where the apps are. It is a new start of the program, never a copy of the service with its threads, and the caller's connection is closed to it.
- **What ends with it.** Everything the library started from it: the whole process group is killed. A process that left the group does not hold the call: its output is not waited for. If the service itself is killed, the process ends too, and systemd ends whatever is left of the unit.
- **A fault in the library**, on what a source sent, ends that one call's process. The service and the other calls go on.
- **What others on the machine see.** Nothing of what is asked: a call goes to its process on standard input, never as an argument, which every account can read.
- **Limits.** Eight connections at once. A refresh is shared by its callers, so many callers do not start many. The unit bounds memory and tasks. When that memory is used up the kernel ends one process, and with it one call; the service goes on (`OOMPolicy=continue`).
- **A source that fails** ends a Look of its own apps. When the runtime is looked for in the other sources, one that fails is passed over as long as another has it; when none has, the answer is that failure and not `no-runtime`.
- **When it cannot tell.** A caller it cannot place is refused. A source whose settings cannot be read is `BadSignature` and is not asked. A field it cannot fill is left out, with a word that says why.
- **What is written.** The account's Flatpak folder only, by Flatpak's library: a source's list and its catalogue. Both are replaced whole: after a crash, or a refresh that is killed, one whole catalogue is there, the old one or already the new one. The unit hides everything else of the person's: their files, and their session's sockets. So a fault in what reads a source's bytes finds neither.
- **The journal.** One line for each failure, with the library's words on one line. The service logs refusals, and calls that are not calls, once in a hundred. `rouge-apps-rules` logs each one: every question is a process of its own, which knows of no other.

Not covered: another unsandboxed program of the same person can change the account's Flatpak folder at any time, also between the check of a source and its use. It could do the same without this service.
