# Dev environments: apps, terminals and links

The design for environments that belong to a person, not to the computer, and for the apps that a person links to them (task T826, 2026-12-28).

**Decided:** what follows from [D409](../decisions/D409-apps-and-dev-environments.md), D420, [D432](../decisions/D432-a-person-links-an-app-and-a-server-in-each-environment.md) and [D457](../decisions/D457-a-linked-app-opens-in-its-environment.md); the last section says what the owner answered. The rest is the design that the pieces are built from, and changes with what they find.

**Built:** the helper with its first call is in every image since 2026-12-28 (T2355): it answers for host commands and runs none. Dev mode's switch is built in the account service (T2352), and environments, the terminal and links are tasks of their own (T2353, T2354, T2356).

"Tried" means in a virtual machine (aarch64, with the apps micro and CPU-X from Flathub) or in the earlier trial of T475. "Measured" means in the same machine.

## In short

Dev mode is one account's, for administrators. With it on, the account has environments: a name, folders, a container and a container engine that see only those folders. Our Terminal shows all of them, with sessions that outlive its windows. An app such as an editor is linked only when the person says so; what it then asks to run "on the host" runs in the environment's container. Nothing it asks for ever runs on the real host.

## 1. Dev mode

| | |
| --- | --- |
| Who | One account at a time. Only an administrator, for their own account, with their password |
| Kept | The field `dev_mode` of the account's record, set by the account service's `SetDevMode` (T2352). No program of the person can set it |
| On | Environments in Settings; Terminal; the offers of section 3. A first environment (folder Projects) is made, and its image starts to download ([below](#the-image)). Nothing else runs until used |
| Off | Environments and their sessions stop (asking first), grants are removed, "in work" entries go. Records, folders and images stay |
| An account no longer an administrator's | As off |

With dev mode off, apps are refused exactly as today. It never loosens D413.

**The first environment (built, T2867).** It is called Development and has the folder `~/files/Projects`. It is made once for a person, right after the switch; making it needs no network. A mark beside the records remembers that, so it does not come back when it is removed or when the mode is turned off and on. A person who already has an environment is given no other.

**The person picks the image of an environment they make** (decided by the owner, 2026-12-31: "we also let them pick the base image when creating + the folders it has access to"; built, T2937): from a short list, [below](#images). It does not change afterwards. The first environment starts from the default.

<a id="the-image"></a>**The image is downloaded from the making on (built, T2986).** The owner, 2026-12-31: "Could we start building the env as soon as it's created?" Settings' creation and the first environment start the download; the first terminal session then has less or nothing to wait for. The price is a download of some 400 MB that the person did not ask for by name, and an environment that is never used costs it too. So:

- **Metered connection:** nothing starts by itself, and it says that this is why. A session or Settings asking downloads all the same. Otherwise, as with no network, it starts by itself once the connection is not metered: at the next sign-in, when the helper next starts or when the list of environments is next asked for, whichever is first, and not at the moment the network changes. One the person stopped stays stopped.
- **No network:** it says so, and is tried again at the next sign-in and when the helper next starts: once each time, with no timer and nothing watching.
- **A sign-out or restart that cuts a download:** it goes on at the next sign-in, unless the connection is metered.
- **Stopped by the person, or any other failure** (disk full, image not found, broken data): the retry is the person's.
- An environment made by the command `rouge-env create`, and one from before this that was never started, is downloaded at its first use.

Until then the download was made at the first use (T2867), so that nobody's line was used unasked. `List` says how far it is, or why it failed, and a new try takes up what is there already. Which image is the default stays open (T2867); the images are named in one file of the image and nowhere else.

**Who says whether it is on:** the account's file, `/run/rouge/accounts-list/<uid>.json`, and nothing of ours besides (T2352). Settings, the desktop and the helper each read it; the environments' interface has no call for it. Three states: on, off, not known (no file, for a moment while the account service starts again). The helper reads it again before it begins anything, begins only at "on", ends only at "off", and at "not known" does neither.

## 2. The parts

| Part | What it is |
| --- | --- |
| Environment | `~/config/environments/<id>/`: record (id, name, color, image, folders) and the engine's store. The id is random and never changes |
| Its engine | Podman in a view holding only the environment's folders. Starts at first use, ends when no container runs (T475). Changed folders are had at the next session with no restart, unless something of the person's runs in it or a client stays connected; then it keeps the old ones until it is stopped (T2986) |
| Its container | One main container, where commands and sessions run, of the image the environment was made with |
| A link | In the app's record, `~/apps/<app id>/`, by environment id, so a rename keeps it and removing the app removes it |
| `rouge-environments` | One helper per signed-in person, with no right the person lacks. Starts engines, holds links, answers host commands, serves the terminal, passes the engine's socket |

**An environment may have no folder of the person's** (owner, 2027-01-01, T3152: "There are use-cases for a 100% isolated env."; built). Its shells and its linked apps' commands then start in the home inside the container, and none of the person's files is mounted. Until D584 is built it is not apart from the network: it shares the person's, `localhost` included.

**The home and Homebrew outlive the container** (owner, 2027-01-01, T3153: "we probably want to persist the user's home in the dev env, so that they can reset the env and still keep their brew software + config"; built on the system's side). `/root` and `/home/linuxbrew` lie beside the environment's record and are mounted into its container; everything else is in the container.

| | Goes | Stays |
| --- | --- | --- |
| Stop | what runs | everything else |
| Rebuild | what was installed or changed in the container outside the two | home, Homebrew, folders, links, name, the containers the person started |
| Remove | all of the environment | the person's folders |

- **Rebuild** takes the newest build of the same image. The release does not change. The old container can be used while the new one is downloaded; the exchange takes a few seconds and ends the sessions.
- An environment from before this moves its home out at its next start. Where that cannot be done, it works as before and cannot be rebuilt.
- After going back to an older system, an environment that has moved does not start there, unless its folders are changed there.

**The helper replaces Flatpak's session helper.** Host commands are a D-Bus call to `org.freedesktop.Flatpak`. Flatpak's helper owns that name, runs such commands on the real host, and also answers `RequestSession`, which `flatpak run` needs. Ours takes the name, writes `RequestSession` itself (about 150 lines) and has no code that runs an app's program on the host. No patch. The image drops Flatpak's unit and activation file, and every build tests who owns the name.

**Rules it keeps.**

- The caller is identified by the kernel: the app's bus proxy, its process handle (pidfd) and the `.flatpak-info` that the app cannot write. Sub-sandboxes, unsandboxed programs and sandboxed `RequestSession` are refused (tried, without pidfd).
- The app's variables and arguments are data for the command. None reaches Podman on the host (tried).
- Podman for an environment runs inside that engine's limited view, or through its socket.
- Anything a container can write is opened without following links.
- An external drive reaches an environment only as a mount that goes away with it, or not at all. A bind mount held by an engine keeps the drive from resting and from being taken out (the external drives' trial).

**Host commands, as tried:** same folder path on both sides (any other working directory becomes the first folder), input, exit codes, extra descriptors, signals, Ctrl-C and terminal size work. A command killed by a signal reads as exit code 128+n. A stopped, removed or unlinked environment gives an error, never the host.

**Decided, not built ([D584](../decisions/D584-dev-environments-do-not-reach-the-computers-programs.md), owner, 2027-01-02, T2939): an environment does not reach programs of the computer outside of it, nor another environment.** Each environment gets a network of its own, below the person's. The browser and the person's apps reach what listens in it, and it reaches the internet and other computers at home. There is no setting that opens it; linked apps may be allowed later. Two environments may both use a port: the one that started first is reached, and Settings says so. What follows describes today's state.

**The network (one per person, T2143).** An app and a rootless container share `localhost` only if both are in the person's network. So nothing of ours forwards ports, and the old piece for it falls away: no forwarder, no list of ports in Settings, no rule of its own for a second account (two people's port 3000 do not meet). A port the environment's container listens on is reached as `localhost:<port>` when the port is published to the person's network, or when the main container uses that network as its own (proposed; not tried). Containers that a project starts itself (compose) publish ports as on any computer. The home network no longer reaches such a port; showing a site to a phone waits for T2334's switch.

**What the helper does to start an engine there:**

- It starts it through the same launcher as an app: wait for `rouge-person-net.service`, enter the person's network the way T2143 puts Podman's own services there (an engine enters the outer of its two layers, with Podman's mapping, and then goes into a user namespace of its own, from which it uses the person's network), then build the engine's view of folders and start `podman system service`.
- No holder, no engine: the start fails with a reason. Never the computer's network.
- What runs in an environment's containers is asked to end before it is ended: it has 10 s at a stop, a restart or a shutdown, and 5 s at a sign-out. When dev mode is switched off it ends at once.
- A holder that died: each of the person's engines stops, and the next call to it starts it in the new network. Their containers and sessions end. Settings says why, and so does the last line each terminal shows: a person outside Settings must not see a terminal end for no reason. The helper keeps the cause and the sessions that ended until sign-out, so Settings and Terminal can read them after reconnecting.
- Containers are started only by that engine, so none lands outside. `rouge-environments` itself stays where it is: its socket and D-Bus need no network.
- An environment reaches an app that listens on `127.0.0.1` through `--map-host-loopback` in the image's `containers.conf` (T2143's line); not needed for a container in the person's own network.

T2143's trial showed the shared `localhost` with containers from a Podman started inside; not with our limited view around it.

### Images

**Open:** which of these is the default (Debian meanwhile, T2867), and whether this list is the one to offer. Letting a person type any image name is not offered in Settings; the command `rouge-env` takes one.

**Built (T2937), the list:** an image comes from an official or widely used publisher, is made for x86_64 and arm64, has glibc (editors' servers need it), has git, and runs as our container does, as root that is the person outside.

**Built (T3103, the owner, 2027-01-01), the images are our own:** copies of the definitions of the images that were offered before, in `os/toolbox-images`, each with a note of where it comes from, so that we can tune them and still take its changes. Debian and Ubuntu follow devcontainers' base images, Fedora follows the package list of its toolbox image. A workflow builds them for x86_64 and arm64, tries each with Podman, and publishes them from `main` at each change and each week, under the tag below and a dated one. The tags move: a new environment gets the newest build, and one that exists keeps its image. Left out against the originals is Oh My Zsh, which would be fetched unpinned at each build; git is the distribution's own.

Times tried on 2026-12-31 with the originals, sizes of ours on 2027-01-01, on arm64 (a Linux build machine, real containers, pulled with no account; "size" is the download, compressed, and on disk for arm64):

| Id and name | Image | Size x86_64 / arm64 | On disk | Download | A prompt after it | `apt`/`dnf` installs a tool | Tools there |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `debian`, Debian 13 | `ghcr.io/rougeos/rouge-toolbox-debian:13` | 315 / 306 MB | 817 MB | 13 s | 0.3 s | 3 s | git 2.47, gcc, make, sudo, curl, zsh |
| `ubuntu`, Ubuntu 26.04 LTS | `ghcr.io/rougeos/rouge-toolbox-ubuntu:26.04` | 284 / 273 MB | 802 MB | 10 s | 0.2 s | 2 s | git 2.53, gcc, make, sudo, curl, zsh |
| `fedora`, Fedora 45 | `ghcr.io/rougeos/rouge-toolbox-fedora:45` | 394 / 368 MB | 1.1 GB | 10 s | 0.2 s | 13 s | git 2.98, sudo, curl, python3; no compiler |

In all three: the session is `bash` as root; a file made in a project folder belongs to the person outside; Ctrl-C ends a command and the session goes on; the terminal's size follows the window; after "Stop" and a new session, what was installed is there. Download times are of one fast line and say little about another. An image pinned by digest (`name@sha256:...`) downloads and runs the same way (tried with the original Ubuntu one).

Not listed: Ubuntu 24.04 (`devcontainers/base:noble`, 298 / 290 MB, passes all of it; one Ubuntu is enough), openSUSE Tumbleweed (`registry.opensuse.org/opensuse/toolbox`: has no git). Arch has no official arm64 image and Alpine no glibc.

Our images are read without an account, from a registry that documents no limit of pulls, unlike Docker Hub. On x86_64 each is started, entered and stopped by the workflow, which also installs a tool in it; the times there are not measured.

## 3. Linking: only the person

**Offered after an install** to an account with dev mode, when the app is filed under Development or asks to run host commands. The App Store tells the helper; the desktop shows the dialog.

**Decided, not built ([D585](../decisions/D585-apps-that-need-to-run-commands-on-the-computer.md), owner, 2027-01-02, T2980): an app that is useless without host commands needs Developer Mode, and opens only when it is linked.** Without the mode it cannot be installed, and the App Store shows it in gray with the reason. Every other app that asks is installed and opened as today, and the App Store says that some features may not work.

- **Which kind an app is:** the mark `host-commands-optional=true` in `[X-Sandbox-Permissions]` of its metadata says that it works without, from any source. An app of Flatport that asks and has no mark needs the mode. For every other source the image has a list of those that need it.
- **Where it holds:** the apps service refuses the install, with a reason of its own in `Offer`; our Flatpak refuses the start, from the Dock, a file, another app or the command line alike. The desktop asks for the link instead of starting it.
- **An app that is installed already** and comes under the rule stays, with its data, and says why it does not open.

**Offered at the first host command** of an app with no link:

1. **How the call reaches us.** Without dev mode the app's bus filter refuses the name before anyone hears it. With dev mode on, our Flatpak (patch 0021) lets an app **whose package asks for that name** talk to it: no other app, no other account. Dev mode is read from the account service's list, which only root writes. A linked app's folders come from the link itself, a file of the person's in the app's record, `~/apps/<id>/rouge-link`; there is no root-owned grant of a link. The reason: an app sees only its own folders inside `~/apps/<id>` and never the record ([spec 03](03-apps.md), sections 4.2 and 4.4), so no app can write its own link, and the right to dev mode comes from root's list. Any program of the person's outside a sandbox can write the file, and can as well answer "yes" to the question about `~/files`, which holds every folder a link can give.
2. **Refused at once, not held.** The call gets "Access denied: this app is not linked to a dev environment", which `flatpak-spawn` prints. A D-Bus call gives up after 25 s by default, too short to read a dialog and choose; editors also fire several such calls at start. The person runs the command again after linking. It works then without a restart, unless the app was already open when dev mode was turned on. The dialog keeps two things apart: the command can be run again now; the folders and the engine need the app to be opened again.
3. **No nagging.** One open request for an app, one dialog at a time. "Don't Link" (`Answer` with no environment) is remembered until the person links the app in Settings or removes it. Closing the dialog is not that (`Dismiss`): it holds until sign-out. A request also ends by itself: app removed, link made in Settings, dev mode off, sign-out.
4. **What the desktop is told:** the app id and installation, the copy's id, the reason and the environments. Never the command, its folder or other text the app sent. The dialog's last state says that the command has to be run again.
5. **The dialog comes by itself,** so it never takes the keyboard, nothing in it can be pressed in its first moments, and it is never behind the lock. Environment names are the person's text, long or right to left; the desktop cuts them.

**The copy's id is the compositor's too: yes.** `flatpak run` gives the same instance id to the sandbox's security context (`common/flatpak-run-wayland.c`, `set_instance_id`, line 238) and to `.flatpak-info`, and our compositor keeps it (`desktop/compositor/src/sandbox.rs`). It holds for apps on Wayland.

**Locks.** A host command has two: the bus name, by dev mode, and our service's own check of the link. An app that asks for the name and has no link has one in a dev account: the helper's check. So the name must be ours or nobody's. The patch can also narrow the grant to the host-command interface alone.

**The change to the permissions, for the owner (D190):** "When dev mode is on for your account, any app whose package asks to run commands on the computer may send that request to Rouge's environment service, which runs nothing until you have linked the app, and never outside an environment."

**What the dialog says:** "Editor can read and change everything in work, including what you type in its terminals." With "Link" and "Don't Link", and the environment to choose if there are several.

**What unlinking promises.** It ends the commands that the app started, as far as they did not hide on purpose, and from its answer on none of the app's commands is taken or begins. What a program left in the environment stays there, as with anything that ran in it: no system can promise otherwise to someone who has a shell there.

**What a link gives.** For that account and app: host commands (if the package asks), each folder of the environments (opened through no link, beneath `~/files`, and mounted by that descriptor; one inside another is left out), and the engine's socket. The last two apply at the app's next start. The helper listens in the folder Flatpak already shares with that app, `$XDG_RUNTIME_DIR/app/<app id>/rouge-environments/<environment id>.sock`: one socket an environment, removed with the link. If the app is open when a link is made or removed, Settings says so and offers to start it again: a new link's folders and socket count from that start, and a removed link's folders stay open to the app until then, while its socket and its commands stop at once. What stays, and is said on unlink: the linked folders, files already open in them included, until the app closes. Nothing is closed, started again or run again by itself, so no work is lost. `DOCKER_HOST` names the first. An app that can use several sees both; one that cannot uses that one. Grant files must learn names with spaces. The link names the app's installation (the apps service's identifier): removing the app ends its links and remembered refusals, also when its data stays.

**The app's own icon** opens the environment linked first. The link writes that environment into the person's Flatpak override for the app (`ROUGE_ENVIRONMENT`, `DOCKER_HOST`, the folders), so **every start gets it**: the icon, a file that is opened, another app, a terminal. No start waits for a call. The desktop follows the list of linked apps, so it knows the label before the press.

- **"Editor in home".** The desktop asks `Prepare`, gets what `flatpak run` needs in addition, and starts the app itself.
- **Which environment a copy is in** is read from its `.flatpak-info`, where `flatpak run` records that variable and the app cannot change it (read in the source). The helper takes only an environment the app is linked to.
- **One at a time.** A file opened while the app runs goes to that copy, whatever its environment. Asking for another offers "Close and open in home". An app linked to two can reach both, and the person is told before the second link.
- **After a sign-in** the desktop asks `Prepare` with the id it kept, so an app comes back where it was. An environment that is gone or unlinked has its own error, and nothing is opened.

**What ends, and what stays.**

| The person… | At once | Stays |
| --- | --- | --- |
| takes a link away | open socket connections close, host commands are killed, the next is refused | what a program left in the environment, such as containers it started or a process that hid from the app's commands (tried); "Stop" ends it |
| removes the environment | sessions and containers stop, links and grants go, its store is deleted | the folders |
| removes the app | links and grants go | the environment |
| signs out | everything stops | records and links |

## 4. Terminal and the session keeper

**Where.** Inside the environment's container, one small process per session, started from a program mounted read-only from the system. With no session, nothing runs. Nothing on the host parses what a session prints but the Terminal. The helper connects to its socket from outside; the container's user must map to the person for that.

| | |
| --- | --- |
| Windows | Several may attach; the last typed in sets the size, and all are told it |
| Attaching again | The size, then the replay, then its end marked, then live output |
| Ids | Never used twice. Attaching never starts a session |
| A session ends | Its shell exits, the person ends it, the environment stops, or sign-out. Closing a window detaches |
| Running unseen | Terminal and Settings list every session, detached ones too |
| Who reaches it | Of the apps, Terminal only, through a socket in its own runtime folder |

**What a program inside the environment can do to it,** a linked editor included: read and type into every session, end them, or stand in for one. It can do as much by changing the shell's start files. It cannot reach the host: the helper opens the socket without following links and bounds every message, and Terminal treats all output as untrusted (and asks before anything reads or sets the clipboard, T1031).

**The keeper is our own, `rouge-session`, in Rust** (T2354). It holds one session in the environment and keeps the program's output as written, not a picture of the screen: 4 MiB of the normal screen and 1 MiB of the full one. A window that attaches reads it again. Queries and what would act again (clipboard, notifications, bell) are left out.

**Trials, against tmux, cell by cell, history included.** A keeper on the `vt100` crate lost styles, links, line drawing and the scrolling region, and did not pass. zmx 1.0.2 (MIT) kept nearly everything: tabs came back as spaces, an editor lost its message line and one keypad mode, 9 cells of a dialog lost their bold colour. Ours, in the same trial, differed in no cell.

**What ours costs.** History is limited in bytes: with a colour for every letter, about 3,000 lines of 80 columns come back. What was drawn once outside a scrolling region is lost when the history is cut, until the program draws it again. Memory of a holder: 4 MB with 12,000 plain lines, 18 MB full.

**zmx** stays possible: the frames between a window and the holder are ours, and another holder can stand behind them. It needs Zig (D468).

**A terminal of another maker with a server in the environment** (D432). Where the connection between such an app and its server is not published, as with Rex, ours is separate, between Terminal and the helper; a second protocol can be added there. A person can install such a server in an environment themselves.

**Later, not ruled out:** remote environments and other devices: a second transport for the same messages, an identity for each computer and account, and a "where" on each environment. No network listener in the first version. VPNs are their own tasks (D412).

## 5. Interfaces for Apps and Kit

Varlink, with errors as `Refused(reason)`, `NotKnown` and `BadRequest`, as in the [account service](26-account-service.md). The interface file is written out in full and comes with the first piece that offers it (T2353). App ids: `com.rougeos.Settings`, `com.rougeos.Store`, `com.rougeos.Terminal` (D227).

| Who | Calls |
| --- | --- |
| Settings | `List` (with each session's id, name and windows, and how far the image is; no right to attach), `Images`, `Create`, `Rename`, `SetColor`, `SetFolders`, `Stop`, `Remove`, `Fetch`, `Apps`, `Link`, `Unlink`, `Links` |
| The desktop | The same, and `Requests`, `Answer`, `Dismiss`, `Prepare`, `CopyEnvironment` |
| App Store | `OfferLink(app, job, installation)`: checked when offered and when answered, once a job |
| Terminal | `List`, `Sessions`, `NewSession`, `EndSession`, `Attach` |

**A color each** (decided by the owner, 2026-12-31: "Give them a random color each that we will also show in the terminal app. Add the possibility to edit the color. (Same terminal icon, with a color. This way we can show the color on the linked app icons too)."; the service's part built, T2951). One of eight words, red, orange, yellow, green, teal, blue, purple, pink, which `List` gives to Settings and Terminal; the shades are the desktop's. A new one gets a random color that no other has, while one is left. `SetColor` changes the record alone. An absent or unknown word reads as one worked out from the id. **Not built:** showing it in Terminal and on linked apps' icons.

**Which apps Settings offers to link** (decided by the owner, 2026-12-31: "only apps that enable host run appear in that list"; built, T2937): `Apps`, the installed apps whose package asks to talk to `org.freedesktop.Flatpak`. A person's override does not count in it, though the bus filter does count one (section 3): an app granted only by an override can ask to run commands and is not in the list.

**What Apps builds:** the Environments page and an app's links in Settings, the switch beside T1607's, the Store's offer, Terminal. **What Kit and the desktop build:** the link dialog, "Editor in work", starting it, the environment's name in the menu bar. The account service's call for the switch is designed once, with T1607.

## 6. Order of building

Each piece is of use without the later ones.

1. Dev mode's mark and switch, with T1607.
2. Environments, engine and main container; the page in Settings. After T2143 has moved apps and Podman into the person's network.
3. The holder of sessions and the helper's terminal calls (built, T2354), Terminal.
4. The helper takes Flatpak's name, `RequestSession` only; every app test stays green.
5. Grants per account, the dev-mode grant, links, host commands.
6. The two offers, the dialog, the apps menu.
7. Folder grants and the engine's socket. VS Code and Zed tried in their windows on x86_64; `localhost` checked from an app to a server in an environment (section 2, "The network").
8. An engine for one app alone.

**Built (T2353):** the record, the engine in its limited view, one main container on the person's network, containers with networks of their own beside it, and the command `rouge-env`. Folders are at or under the person's own files; an engine and its containers are in `app.slice`, so they are paused and ended as an app is.

**Built (T2867):** the first environment, the image's download with its progress, and the calls of Settings. The Terminal may call its five and no other.

**Built (T2937):** the list of images, `Create` with one of them, and `Apps`. **Built (T2951):** each environment's color and `SetColor`.

**Built (T2356, the first part):** links, their requests and calls, a linked app's host commands in the environment, and the environment's folders at the app's next start, as section 3 says. The engine's socket is not built.

**Not verified:** a real editor's window; a real Terminal at a session; a start made from a link's override; grants of single folders; the limited view inside the person's network, and `localhost` from it; x86_64.

## 7. Answered by the owner (D457, 2026-12-28)

All three as recommended:

1. On accounts with dev mode, an app that asks to run commands may send that request to our service. Nothing runs until the person links it.
2. A linked app's own icon opens it in the environment linked first.
3. A linked editor can see and type into that environment's terminals. No wall inside the environment: programs of one user in one container reach each other, as with tmux. Nothing is offered or listed to an app for it.
