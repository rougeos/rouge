# rouge-apps

The App Store's service: what is installed, what an app of a source is, a source's catalogue, and installing, updating and removing apps. How to call it is in [os/docs/apps-service.md](../../docs/apps-service.md); the names and types are in [com.rougeos.Apps.varlink](com.rougeos.Apps.varlink). Tasks T807 and T516.

It runs as the person, in their own service manager. It is there from the sign-in on, for its own updates, and answers on `$XDG_RUNTIME_DIR/rouge-apps/apps`.

## How it is made

| File | What is in it |
| --- | --- |
| `src/main.rs` | the socket, who may call, and the answers to a `Refresh` |
| `src/worker.rs` | the process of its own that answers each call, and its time limits |
| `src/wire.rs` | the calls and answers, held to the interface file by a test |
| `src/apps.rs` | List, Look, Access, About and Refresh |
| `src/description.rs` | what an app says of its settings (D578): the reader of `SettingsPages` and the image build's check |
| `src/page.rs` | `settings-page`, this program under another name: the sandbox of an app's settings page |
| `src/links.rs` | which names are an app's own kind of link, and which desktop entries declare one (`Links`, D473) |
| `src/open.rs` | which apps are open, and the mark of it that `List` and `Watch` carry |
| `src/changed.rs` | the marks of the sources and their catalogues, and which source supplied each |
| `src/flatpak.rs` | the thirty or so functions of Flatpak's library it uses, and all the `unsafe` code that goes with them |
| `src/sources.rs` | the sources the image names, and whether the account still checks them |
| `src/refresh.rs` | one refresh at a time, shared by its callers |
| `src/failure.rs` | what a failure of the library's means to the caller |
| `src/permissions.rs` | what an app gets and what it is refused, one by one, from what the library says |
| `src/rules.rs` | the question of what an app gets, asked of a second unit: both ends |
| `src/jobs.rs` | the jobs, one after the other, what is written down of them, and the service's own updates |
| `src/languages.rs` | the person's languages in their account, that of their formats too, and the moment they change |
| `src/halves.rs` | an install and an update in two halves, a removal and the cleaning: both ends |
| `src/framework.rs` | whether an app and its framework fit |
| `src/data.rs` | whether an app's folder has data |
| `src/records.rs` | each installed app's record, `~/apps/<id>/app.toml`, and the copy of them that the service reads |
| `src/reserved.rs` | the ids that are kept for the system's own apps |
| `src/settings.rs` | what a first install puts in an app's settings |
| `src/bus.rs` | five errands on the buses and to `rouge-answers`: both ends |
| `src/hold.rs` | when the computer's idle sleep waits for an update |
| `src/landlock.rs` | how the units without mounts close the person's files to themselves |
| `src/lock.rs` | Flatpak's own locks, taken as it takes them |
| `src/names.rs`, `src/bin/names.rs` | an app's name and version out of a source's catalogue, read in a process of its own |
| `src/kinds.rs`, `src/bin/names.rs` | the kinds of file that the installed apps bring (`FileKinds`), parsed in that same program |

**A first install writes a few settings into the app's own folder** (D446), from the list `/usr/share/rouge/flatpak/settings` ([os/files/flatpak/settings](../../files/flatpak/settings)): only a file that is not there, never an existing one, and no link is followed. An update writes nothing. An app installed with the `flatpak` command gets nothing.

**Each app that the account installed has a record**, `~/apps/<id>/app.toml` (spec 03, 4.2; T770): its id, name, whether it is installed or removed with its data kept, and for each branch the source, a random identifier of the install, when it began, and Flatpak's mark of that install. The identifier stays through updates and is another after a reinstall; it is what `List` calls `installation`. An app of the image has none.

- Only `rouge-apps-place` writes it, each time whole (a temporary file, synced, renamed): after an install or an update, around a removal, and at each start of the service (`Records`).
- A removal says `removed` in it before the program goes, and takes that back if it fails. One that a power cut stopped is finished at the next start. The app's name and picture are kept with it.
- The service cannot see `~/apps`. `rouge-apps-place` keeps a copy of the records in `~/config/flatpak/rouge-records/index.json`, which the service's unit only reads; `List` takes `installation` and `kept` from it. The records are the truth.
- An app that was installed before there were records gets one at the service's start. Its data is not touched. A folder that the person deleted whole is not made again, also not by a removal.
- An app that was uninstalled without the service is said to be removed at the next start, but only where the copy knew it installed: a restored account has its records before its installation.
- Whether a folder has data (`src/data.rs`) is asked of `rouge-apps-place` for each `List` and `Read`. It reads names and kinds, follows no link and has an end.
- A sandboxed app is given only the folders inside `~/apps/<id>`, never that folder: it cannot read or change its record.

**Each call is answered in a process of its own**: the same program, started for one call and ended after it. Flatpak's library looks at a request to stop only when bytes come, so a call to a silent source cannot be stopped from inside: it tries six times, a minute each (`common/flatpak-utils-http.c`). A process can be ended on time. The service itself only checks callers, reads calls and sends answers.

**A change is made in two halves, each a process of its own in a unit of its own.** `rouge-apps-pull` downloads and checks: it has the network, and can write in Flatpak's repository and nowhere else. `rouge-apps-place` puts in place what came, removes and cleans up: it has no network and no way to any service, and the person's files are open to it, because some apps bring a script of their maker's that Flatpak runs in a sandbox, and a process under Landlock cannot start one.

- The first hands over its whole plan, each part with its build and its languages. The second does that and nothing else, and looks at the end whether it is in place.
- They cannot be in the service's own unit, for the reason below.
- Both run in `rougeinstall.slice` (T2605): normal weight, a limit on memory, never paused by the memory guard nor offered to the person, and ended by the kernel before an app when the computer's memory is used up. The service itself stays in `session.slice`.
- Each takes one job, and a second one waits for it: the sockets allow one process each.
- The first holds Flatpak's `repo-lock` from before it shuts itself in. Flatpak takes the file away when nobody holds it, and a Landlock rule is for the file it was made with.
- What nobody put in place is taken away at the end of the job, never between the halves. Flatpak's repository is then pointed at the builds that are in place again, so that the next update is a small one.

**The bus is a third unit's**, `rouge-apps-bus`, with five errands: the session's bus reads its service files again, does the login service say that nobody uses the computer, and the two below. Whether the connection is one that costs is in the file of `rouge-network` ([os/services/network](../network/README.md)), which the service reads itself.

**The hold on sleep is a fourth unit's**, `rouge-apps-hold`: `systemd-inhibit` with fixed words, there as long as the service's connection to it and five minutes at the most. It takes a block on idle only, which any of the person's programs may take anyway.

**What the person answered to an app goes with it** (`os/services/answers`), so that another app of that name is asked about anew.

- The portals and `rouge-answers` forget an app when its last copy is removed, and again when an app that was not there is installed, before it is in place.
- When the service starts, `rouge-answers` forgets every app that is not installed any more: one can go by the `flatpak` command too. When the list of what is installed cannot be read, nothing is forgotten. The system's own apps are not Flatpak's and keep their answers. Any other program that is not installed as an app loses its at each start.
- An answer that could not be forgotten is a line in the journal, and so is an image without `rouge-answers`. Neither stops an install or a removal.

**What an app gets is asked of a unit of its own**, `rouge-apps-rules`: the same program, with one question on its standard input. Flatpak's library takes the image's rules only from files that are root's. In a person's unit with `ProtectSystem=` and its like no file is root's (`os/docs/service.md`, "The per-user unit"), and the service must keep those, since it reads what a source sends. So the second unit has none of them, and no network either. Before it reads the question it closes every file to itself but the rules, with Landlock.

Flatpak's functions are declared by hand. The published bindings (`libflatpak` 0.7.0, MIT) bring about 44 crates and stop at Flatpak 1.11, so they lack the call of ours that says what an app gets (T782).

## Threat list

- **Who can reach the socket.** The person's own programs: the folder is 0700 and the socket 0600. A Flatpak app does not see it. One that was given the folder is refused by `rouge-peer`'s check, before anything it sent is read.
- **What it can do that its caller cannot.** Nothing. An install, too, is what `flatpak install` does for the same person. It runs as the person, and any unsandboxed program of theirs can write the same Flatpak folder and ask the same sources. That is why only those programs may call. A sandboxed App Store gets its own line later, with its own reading (T516).
- **What a caller controls.** One message of at most 4,096 bytes, parsed straight into its type. An app's id and a source's name are held to Flatpak's own rules before they are used, and a source must be one the image names. No address, path or option can be given. A build is 64 digits, a job and an installation are 64 characters at the most.
- **What the service itself reads of an open app.** While someone watches, it reads Flatpak's notes of each start once a second, with its own code and not the library's (`src/open.rs`): `pid`, and `info`, which holds what the app says of itself (its metadata, the maker's text). Both must be plain files, of at most 64 bytes and 256 KiB, opened without waiting, and of at most 512 starts; else, or where the note of an open app cannot be understood, what is open is said as not known. `info` is parsed by GLib's key file reader. An install or update of an app that says more than 64 KiB of itself is refused.
- **What the service itself reads of the sources.** While someone watches, once a second: the account's `config` and each image source's keys, plain files of at most 256 KiB and 1 MiB, and where its catalogue's `active` link leads (`src/changed.rs`). What leaves is SHA-256 of them, and of an address without its sign-in and its query.
- **What the service itself reads of the person's account.** Its own row in the list that `rouge-accounts` writes (root's file, at most 1 MiB): the languages and the formats, each up to its first `_`, `.` or `@`. They go into Flatpak's setting for this account and nowhere else.
- **What the service reads for `Links`.** The desktop entries that installed builds export, which strangers wrote: plain files named for their app, no link followed on the way to them, at most 64 of an app and 256 KiB each, parsed by GLib's key file reader in the call's own process; and, of each that declares the kind, where the same name leads in the exports folders of the session's `XDG_DATA_DIRS`. An app says which kinds it takes, and can name any; what it cannot do is be named for one of the system's own. Who gets a link is not decided here.
- **What a source controls.**
  - Its list and its catalogue. Both are signed, and Flatpak's library checks them. The service asks only a source whose checks are still on in the account; for one of ours, only at the image's address and with the image's keys (D406).
  - Who made a package. `About`'s `is_packaged_by_source`, and the maker's address with it, come from a mark in the source's list, and only of a source that the image confirms as a whole. Such a source is relied on to take the mark out of every package, and to sign its list. The word changes what the question says, never a switch.
  - What Flatpak's library reads before a signature is checked: the answers of its server, over HTTPS.
  - The catalogue's texts, which strangers wrote. They are read by `rouge-apps-names`, a separate process that can only read its input and write its output (seccomp), with a limit on its memory (16 MB, a resource limit). It answers a list in JSON, one entry for each build, of which the service reads 64 KiB. Of each text in it the service gives on one line of at most 200 characters, without control characters and without those that turn the text around or are not seen. The App Store still shows it as text and nothing else.
  - An installed app's MIME packages, which its maker wrote, at most 64 KiB a file. `rouge-apps-names` parses them too; the service keeps only what keeps to the rules of `FileKinds`, and reads at most 512 KiB of what it says of one.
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
- **`rouge-apps-pull`,** the first half. It reads everything that a source sends, outside the mounts that shut in the service.
  - It can write where a download goes: in `objects`, `refs`, `tmp`, `state` and `.lock` of `~/config/flatpak/repo`, in the file `repo-lock` beside it and in a folder of its own. It can read the rest of `~/config/flatpak`, `/usr`, `/etc`, `/proc` and the folders of the name service, and nothing else of the person's (Landlock). If the kernel cannot do that, it ends.
  - It has the network, and no way to a service of the session or the machine: it can make no `AF_UNIX` socket.
  - Its filter of system calls closes what Landlock does not look at: the mode of a file by its name, attributes, and the person's shared memory, message queues and keys. ostree sets the mode of a file that is open, and times. So for a fault that took it over the time of any of the person's files stays open to be changed, and the mode of a file that it can open.
  - What it answers is held to what was asked: sources that the image names; for an install that app alone, at the build that was shown; for an update only branches of that app that are installed; and no app where only shared parts were asked for. Anything else ends the job, and nothing is put in place.
  - **What stays open:** a fault that took it over could hand over a wrong build of what was asked for, and the second half would put it in place. It could not change the sources' keys and settings, which lie in `repo` as well: what is downloaded after it is checked as before.
  - The second half does not check a build's signature again, because that would find nothing: wrong contents can lie under right names. Only reading and hashing all of it would, and that takes 9 to 18 s for 1.8 GB.
- **`rouge-apps-place`,** the second half. It reads what the source signed and the first half checked.
  - It has no network, and `connect` is closed to it, also as a 32-bit program asks for it and through io_uring. It gets its one task from the service.
  - A maker's script runs in Flatpak's own sandbox, without the person's files and without a network, under the same filter.
  - **What stays open:** the person's files. A fault that took it over could read and change them. It could send them nowhere. A `flatpak install` in a terminal has the same open, with the network and the bus.
  - It is ended after an hour. A cut is safe: Flatpak puts a build in place with one rename.
- **`rouge-apps-bus`.** One errand for each process, one of five fixed words, and apps' ids. An id is held to the same rule as everywhere. A fault in the service could have answers forgotten, which are then asked again. It cannot give one: the socket of `rouge-answers` is closed to the service's unit, the apps, what the session starts of them (`exports`) and the person's own rules are read-only there, and no errand says yes. It has no network and is ended after ten seconds. Of the person's files it sees the folder of the portals' permissions, to read: `flatpak permission-reset` takes the names of their tables from there.
- **`rouge-apps-hold`.** It reads its connection, and what is sent there goes nowhere. Any program of the person may connect. The worst of them holds off the idle sleep for as long as it keeps asking, five minutes at a time, which the portal's `Inhibit` and `systemd-inhibit` let it do anyway.
- **What comes under an id that is kept for the system's own apps** stops the job, also when it is only a part that the app would bring.
- **All three take a task only from the person's own unsandboxed programs**, by the same check as the service, before they read anything of it. Such a program can ask them directly. It can do nothing with them that it could not do with `flatpak`.
- **io_uring is closed in every unit.** With it a program opens and connects sockets, and opens files, without the system calls that the units' filters look at.
- **Time.** A call's process is ended after 28 seconds. A refresh's is ended after two minutes without a byte from the source, and after an hour in all. The caller then gets `Offline` or `SourceDown`; for a List or an Access, which ask no source, `Failed`.
- **What a call's process gets.** The call, after its caller was checked and it was parsed, and where the apps are. It is a new start of the program, never a copy of the service with its threads, and the caller's connection is closed to it.
- **A first half** is ended after five minutes without a byte, after 12 hours in all, when its job is cancelled, and when the service is gone.
- **What ends with it.** Everything the library started from it: the whole process group is killed. A process that left the group does not hold the call: its output is not waited for. If the service itself is killed, the process ends too, and systemd ends whatever is left of the unit.
- **A fault in the library**, on what a source sent, ends that one call's process. The service and the other calls go on.
- **What others on the machine see.** Nothing of what is asked: a call goes to its process on standard input, never as an argument, which every account can read.
- **Limits.** Sixteen connections at once, eight of them a `Watch` at the most. Twenty jobs may wait. A refresh is shared by its callers, so many callers do not start many. The unit bounds memory and tasks. When that memory is used up the kernel ends one process, and with it one call; the service goes on (`OOMPolicy=continue`).
- **A source that fails** ends a Look and a job of its own apps, and of no others. A runtime that is not here is looked for in the sources in the image's order, the app's own at its place in it. Each other one is asked in a thread of its own, the next one after five seconds at the latest, and one that says nothing is left behind (T1987). One that fails is passed over as long as another has it; when none has, the answer is that failure and not `NoRuntime`. The first half names the runtime to Flatpak, which would ask every source for it, one after the other, and wait for each (T1309).
- **When it cannot tell.** A caller it cannot place is refused. A source whose settings cannot be read is `BadSignature` and is not asked. A field it cannot fill is left out, with a word that says why.
- **What is written, by the service itself.** Its own state folder: the jobs that are not done, the setting for updates, when it last looked for them, and which source supplied each catalogue (digests only; one that cannot be read says nothing). And the account's Flatpak folder, by Flatpak's library: a source's list and its catalogue. Both are replaced whole: after a crash, or a refresh that is killed, one whole catalogue is there, the old one or already the new one. The unit hides everything else of the person's: their files, and their session's sockets. So a fault in what reads a source's bytes finds neither.
- **The journal.** One line for each failure, with the library's words on one line. The service logs refusals, and calls that are not calls, once in a hundred. `rouge-apps-rules` logs each one: every question is a process of its own, which knows of no other.

- **What a cut leaves.** The jobs that were not done are written down, so they are shown as `Interrupted`, and what lies there half done is taken away at the next start. A removal is made whole then: with no copy of the app left, its permissions and the portals' answers go. A whole download is kept for a day, for the same call. While a `flatpak` in a terminal holds one of its locks nothing is taken away, and the next job or start does it.
- **A person does not wait for the service's own downloads.** One of those ends when the person asks for something, and begins again after it.
- **An update cannot be held back by a caller.** The setting can: any program of the person's can turn updates off, as it can remove the apps. The store shows the setting.

Not covered: another unsandboxed program of the same person can change the account's Flatpak folder at any time, also between the check of a source and its use. It could do the same without this service.
