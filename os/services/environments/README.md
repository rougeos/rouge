# rouge-environments

A service of each person's session that answers `org.freedesktop.Flatpak`, the name Flatpak's session helper takes on other systems (task T2355, decision [D457](../../../decisions/D457-a-linked-app-opens-in-its-environment-and-shares-it.md)). The helper runs a caller's command on the computer. This service runs no command on the computer: a host command of an app that the person linked to a dev environment runs in that environment ([below](#links)), and every other one is refused. The image has no helper.

The environments themselves are made by a command of the same element, `rouge-env` ([below](#dev-environments-rouge-env)). Which apps are linked to them is said [below](#links).

## What it answers

| Call | Answer |
| --- | --- |
| `org.freedesktop.Flatpak.SessionHelper.RequestSession` | `path`, the monitor folder, and `pkcs11-socket`, the certificate socket, when a server answers on it |
| `org.freedesktop.Flatpak.Development.HostCommand` | A linked app: the command runs in its environment ([below](#links)). Every other caller: `AccessDenied`, "this app is not linked to a dev environment" |
| `...Development.HostCommandSignal` | To a command of the same caller |
| `version`, on both | 1 |

`flatpak run` asks for a session at every start of an app (`common/flatpak-run.c`, `add_monitor_path_args`), and every caller of `RequestSession` gets the same answer. A sandboxed app reaches the name only on an account with dev mode, where its package asks for it (our Flatpak's patch 0021); a host command checks its caller. The name is not one that another program may take over.

## Links

A person links an app to an environment, through `com.rougeos.Environments` on the [sessions' socket](#sessions) (`Link`, `Unlink`, `Links`, `Requests`, `Answer`, `Dismiss`; no app is given the socket). The link is `rouge-link` in the app's record, `~/apps/<id>/`, which no app is shown: the environments by id, their folders, which install of the app it is for, or a "Don't Link". A rename of an environment changes nothing; other folders and a removed environment are written into it; an app that was removed, or installed anew, has no link.

**What a link gives**, with dev mode on:

- the app's host commands run in the environment linked first, in the folder they were started from where that is one of the environment's, else in its first, and in the [home inside](#no-folder) where it has none;
- from its next start, the app has the environment's folders (patch 0021).
- from its next start, the app's own terminal and tasks open in the environment, with no setting in the app ([below](#the-apps-shell)).

### The app's shell

At its start a linked app, one that may send host commands and whose link names an environment, is given `SHELL=/run/flatpak/environment-shell`: [linked-shell](linked-shell), a program of the image, mounted read only (our Flatpak's patch 0024). With its input and output at a terminal it runs, by `flatpak-spawn --host`, the environment's shell in the folder it was started from: `bash` where there is one, else `sh`, as a [session](#sessions) chooses, with the words as they are. Without a terminal it runs the app's own shell, because editors also run `$SHELL` to read their variables. A `SHELL` that the package, the person's override or `--env` says wins. An app with no link or with a "Don't Link", a smaller sandbox inside an app and an account with dev mode off get neither. Zed is also given `ZED_FLATPAK_NO_ESCAPE=1`: once it may run host commands it would start itself outside its sandbox, and end when that is refused. An app that is open at `Unlink` keeps its `SHELL` until it ends. A new terminal there is refused, and one that was open is ended; each then says so and waits for a key. `linked-shell` learns it after a shell that ended with 1 or 137, by a host command with the variable `ROUGE_LINK_ASKED`: the service runs nothing for it, does not ask the person to link, and answers 0 for a linked app and as it refuses any command for another.

A login shell other than these two (`zsh`, `fish`) is not chosen, in a session neither: a person starts it from the shell. A program that starts `/bin/bash` by its path, or asks the account for the shell, and not `$SHELL`, stays in the app.

**A host command.** The service that owns the bus name hears every app, stays shut in and runs nothing: with dev mode off it refuses, else it passes the call, its standard descriptors and the bus's descriptor of the caller's process to `rouge-env serve`, over a private socket (`commands.sock`, `src/command.rs`). It answers 4 calls of one caller and 16 of all at once, gives each command a number of its own, and tells its end once: a command whose end nobody can say is reported killed.

`serve` (`src/env/commands.rs`) takes it only where all of this holds: the caller is an app's bus proxy (`rouge_peer::process`), its sandbox names which install it is and is not a smaller one inside the app's, that install is the one installed now and the link's, the account has dev mode and is an administrator's. Where the app has no link, and no "Don't Link", one request is kept for it, and `$XDG_RUNTIME_DIR/rouge-environments/requests` is replaced so that the desktop reads `Requests`; the same file is replaced whenever `Links` would answer differently.

Then `rouge-env ready` starts the environment, with no descriptor of the app's; only an end (`TERM`, `INT`, `HUP`, `KILL`) is taken meanwhile. All of the above is looked at again under the links' lock, and the lock is held until the engine has the command. The command is a `podman exec` with the app's own standard descriptors, of the holder's `--run` (`src/session/main.rs`), which starts the program and stays until it ends. The app's variables go to it as a file in memory, so they are in no argument and none is set for Podman by its name.

**Ending.** Every command carries `ROUGE_HOST_COMMAND=<app>:<environment>:<number>`, and `--run` shows it for as long as the program runs, also where the program keeps no variable (`env -i`) or is another user's (`sudo`). `HostCommandSignal`, a caller that leaves the bus where it asked for that, `Unlink` and a lost line find a command's processes by it in the engine's control group, with what those started. A signal reaches the program, or with `to_process_group` the program and all it started; `Unlink`, a caller that leaves and a lost line kill them all, `--run` with them, until a pass finds none. The number in the mark is random. `Unlink` stops them all before it kills them, again until it finds no new one, so that none starts another meanwhile; a link made for a new install of the app ends what the earlier one's commands started. A command has 30 s to begin, its environment 15 minutes to start, and none begins where the environment's container was made before it held the holder: it is stopped once first.

**A terminal that is gone** (T2988). The command's terminal in the environment has its controlling end held by the engine for as long as the command runs, so the app's terminal going away hangs up on nothing there. `serve` keeps the app's end too, and when the other side of it is gone it does what the kernel would: `SIGHUP`, then `SIGCONT`, to the program; what is in the terminal's foreground has it from the kernel when the program ends. A shell passes it on to its jobs; what ignores it (`nohup`) goes on. One difference: a program that ignores the hang-up and then reads the terminal waits, where on another Linux it reads the end of the file. A command without a terminal is ended by none of this, and `--watch-bus` is as before.

**What `Unlink` promises.** It ends the commands that the app started, as far as they did not hide on purpose, and from its answer on none of the app's commands is taken or begins. A process that cleared its variables, or runs as another user of the container, and has lost its way to `--run` (its command had ended, it moved itself away, or it ended or stopped `--run` on purpose, as `kill(0, SIGKILL)` does), is not found: it stays in the environment, as anything that ran there may leave something behind. The environment's folders were mounted at the app's start: an app that is open at `Unlink` keeps them until it ends, and its next start has none of them. Settings says so before the link is taken away.

**Limits.** Commands run in the environment linked first: there is no choice per start yet. At most 32 commands of one app run at once, 64 of all (about 25 MB of memory each; when the unit's 2 GB run out, a command's client is ended, not the service). A command of more than 1 MiB is refused, its words read no further than that; the unit that hears the apps has 384 MB, for a message of the bus is read whole first. A variable of several lines, or one of 64 KiB or more, is not passed on (the log names it). The folder a command starts in is a path of at most 4096 bytes. One app has at most 4 calls being answered, however many names it has at the bus. No descriptor but the three standard ones is passed on; a call that brings more is refused. A folder's name with a control character, or that is not UTF-8, is refused when an environment takes it.

**Not yet:** the engine's socket in the app (`DOCKER_HOST`), the app's icon opening it in an environment and the choice among several, the offer at install (`OfferLink`), saying to Settings that an open app has to be started anew.

## The monitor folder

`$XDG_RUNTIME_DIR/rouge-environments-run/monitor` holds copies of `resolv.conf`, `host.conf`, `hosts`, `gai.conf` and `localtime`, where the computer has them, and `timezone`, the zone's name. `flatpak run` shows it to the app as `/run/host/monitor`. The folders of each file, and of everything its links lead through, are watched, and a copy is replaced by a rename. The folder stays over a restart of the service, since running apps hold it.

## The computer's certificates

An app's trust module is replaced by a client of the certificate socket, so that it trusts what the computer trusts, certificates added to it included. Programs that use PKCS#11 see them (GnuTLS, NSS); OpenSSL reads the runtime's own bundle and does not, with this service or with Flatpak's helper.

The socket is a unit of the person's manager (`rouge-environments-certs.socket`). `rouge-environments-certs.service` answers on it: `p11-kit server`, which starts one `p11-kit remote` over the computer's trust store, read only, for each connection. There is no code of ours in it. It is started with the service, and the socket starts it again when asked. Both are started by the first app of a session, not at sign-in: in a virtual machine that start took 17 to 34 ms longer than with Flatpak's helper, once, and a later start of an app about 3 ms longer.

A restart or a crash of either unit leaves running apps their certificates: the processes of open connections stay (`KillMode=process`), and a new connection is answered by the next server. With Flatpak's helper, whose server dies with it, a running app would trust no certificate at all.

**An app given a socket where nobody answers trusts no certificate at all.** So the service opens a connection and waits up to 5 s for the server's first byte before it names the socket, asking again where the connection is closed without one (a server that is starting anew closes those that waited). If there is none, the app is started without it and trusts its runtime's own certificates.

### How many connections

`p11-kit`'s client opens one connection for each process that loads the trust module (`p11-kit/rpc-client.c`, `rpc_unix_connect` from `C_Initialize`, 0.26.6). The unit allows 128 at once (`TasksMax=129`, one of them the server). Each is a process of about 1.7 MB while it is open. A running Chromium and a running LibreOffice each hold one (counted in a virtual machine, both without a window). Past that, an app that starts gets the runtime's own certificates, after the 5 s that the check waits. `systemctl --user restart rouge-environments-certs` starts the server afresh.

## If the service is down

- It does not start: `flatpak run` binds the computer's files itself. The app starts, with the runtime's certificates and without later changes to those files.
- It hangs as it starts: the app's start waits until `TimeoutStartSec=` ends it.
- It dies while apps run: their copies stay as they are until it is back. Their certificates keep working.

## Dev environments: rouge-env

The first piece of [spec 43](../../../specs/43-dev-environments.md) (T2353): named environments, by command. `/usr/libexec/rouge-environments/rouge-env`, run as the person.

| Command | What it does |
| --- | --- |
| `create --name N [--image IMAGE] (--folder DIR... \| --no-folder)` | Writes the record and prints the id. `IMAGE` is an id of [the list](#the-images) or the full name of any image; left out, the default |
| `images` | JSON: the list to choose from, `id`, `name`, `image`, `default` |
| `first` | Makes the [first environment](#the-first-environment) where it is due |
| `run ID [--] COMMAND...` | Starts the engine and the main container where they do not run, and runs the command in the first folder, or the [home inside](#no-folder). Its exit code is the command's |
| `socket ID` | Starts the engine and prints its socket's address, for a Podman or Docker client |
| `stop ID` | Ends the engine and every container of it; what runs in them is [asked first](#asked-before-it-is-ended) |
| `list` | JSON: `id`, `name`, `image`, `folders`, `engine` (`running`, `stopped`, `failed`), `why` where it was ended or did not start, and `containers` (`name`, `image`, `state`). Starts nothing |
| `remove ID` | Stops it and deletes the record, the store, the [home and Homebrew](#kept). The person's folders stay |
| `rename ID NAME` | Another name |
| `folders ID (--folder DIR... \| --no-folder)` | Other folders, from the next use; says so where the engine runs for somebody, and then from its next start ([below](#dev-environments-rouge-env), "Other folders") |

`create`, `rename`, `folders`, `run` and `socket` need dev mode on (the own row of the account's file). A folder of an environment is a directory at or under `~/files`, with no symbolic link, colon or line break in its path.

<a id="no-folder"></a>**No folder** (T3152). An environment may have none: `Create` and `SetFolders` take an empty list, and the command takes `--no-folder`, which has to be said, so that a forgotten `--folder` is still refused. A session, `run` and a linked app's command then start in the home of the user that commands run as in the container (`/root` in the listed images), or `/` where that user has none. No folder of the person's files is mounted, and a linked app gets none from it. Two things of the computer's are still mounted: the program that holds a session (`/run/rouge-session`, read only) and the folder of the sessions' sockets (`/run/rouge-sessions`), beside the name files that Podman writes for each container. **The network is not apart:** the container uses the person's own, so it reaches what listens on their `localhost`, and their apps reach what listens in it. `List` says `takes_no_folder`, so that Settings offers none only where the service takes it. EE59 holds this.

Starting, changing and removing one environment wait for each other. A command does not stop an engine that was running before it and does not answer it; `stop` does.

**No display and no desktop bus.** The engine's view has fresh `/tmp` and `/run` and none of the person's runtime folder, so an environment has no Wayland or X11 socket. `run` and a session pass on no variable of the computer's; a [linked app's command](#links) gets the variables that the app sends, which may name a display, with no socket behind the name. A clipboard tool there fails at once and never waits (task T1031, [D435](../../../decisions/D435-an-environments-programs-never-read-the-clipboard.md)). No environment can ask for windows yet (D409 is later); EE41 holds this.

**What is on the disk.** `~/config/environments/<id>/`: `environment.json`; `store/`, the engine's (its `tmp/`, where a download is written, is emptied at each start); `kept/`, with `home/` and `brew/` in it ([below](#kept)). Its state while it runs is under `$XDG_RUNTIME_DIR/rouge-environments/run-<id>/` and is emptied at each start.

**The engine.** `rouge-environments-engine@<id>.socket` and `.service`, units of the person's manager, in `app.slice` with 4096 tasks at most. The service runs `rouge-person-net podman rouge-env engine <id>`, so it is in the person's network, and does not run without it ([os/person-net](../../person-net/README.md)). `rouge-env engine` then builds what Podman sees:

- `/usr` and `/etc` of the computer, read only;
- a `/proc` of its own processes, a `/sys` with the unit's own cgroups, a few nodes in `/dev`, fresh `/tmp` and `/run`;
- the environment's store, its `kept/` or `kept.new/`, its runtime folder, and its folders at the same paths.

Nothing else of the person's is there, so nothing else can be mounted into a container, by any path or link. Every folder is opened without following a link before it is mounted, as containers can write them. The socket is the service manager's and is not in the view.

The engine has a user namespace of its own, below the one that owns the person's network, with the same ID map, and uses the person's network. The sysfs that shows that network and the unit's cgroups are mounted before the engine goes down, as only the namespace above may. Containers with a network of their own (what compose makes) work: they reach each other by name, what they publish is on the `localhost` of the person's apps, and they reach an app at `169.254.1.3`.

**A start that fails.** The socket closes the connections that wait ([os/docs/service.md](../../docs/service.md), "A start that fails"), so each call costs one try and the socket stays. `rouge-env` asks the launcher alone first, and so says when there is no network; an engine that fails after that leaves why, its own line or Podman's last, in `$XDG_RUNTIME_DIR/rouge-environments/why-<id>`, which is not in its view. A person cannot read the journal.

The main container runs a command of this element's, whatever `ENTRYPOINT` its image has. The main container uses the engine's network as its own (`--network=host`), so a port it listens on is on the `localhost` of the person's apps.

**The person's account name** (T2988). An app that is a terminal asks for the shell of the person's account by its name. At each start of the main container `rouge-session --account NAME` adds that name to its `/etc/passwd`: another name of root, with root's folder and root's shell where the image has it, else `/bin/sh`. It goes after the other entries, so number 0 is still `root`; an entry of that name that the image has is left, and a container whose file is absent or cannot be written starts without it.

**Other folders.** A running engine keeps the view it has, and notes its folders in `view-<id>` beside `why-<id>`. One that is there for nobody is ended at its next use (a session, `run`, `socket`, a linked app's command) and started with the record's (T2986): nothing of the person's runs in a container, as at a stop (the main container's `sleep` alone is nothing), and no client stays connected. A download of its image is not cut: a session waits for it, and the engine is changed after. `restart_needed` of `SetFolders` is true only where the engine has other folders than the record and is there for somebody; then it keeps its view until `stop`. `List` says the same word for each environment, worked out at each call from `view-<id>` and what runs, so it ends as soon as the folders are in force, changed back, or nothing of the person's runs. `List` gives a client that is leaving 200 ms, not 2 s, as it is asked often. At the next start the view has the new ones. A container cannot be given other folders, so `run` keeps a main container that was made with others as an image (`localhost/rouge-env-main`) and makes it anew from that: what was installed in it stays, and the [home and Homebrew](#kept) are mounted again. The image is tagged until the new container is there, so a change that was cut off is taken up at the next `run`. Where the engine cannot say whether that image is there, the start fails: the first image never takes its place.

### When an engine ends

The process that the unit starts stays outside the view (`src/env/life.rs`). It ends the engine and keeps the socket.

**No container for five minutes.** A container runs as long as its monitor (`conmon`) does; the monitor of a command run in one is not counted, as Podman keeps it five minutes longer. One deadline is armed, and only while no container runs: an end of a process of the engine arms it anew. With a container running, nothing wakes.

**No call is lost.** The service does not exit, so the socket is never emptied ([os/docs/service.md](../../docs/service.md)). At the deadline Podman is stopped (`SIGSTOP`), so that it takes no connection, and then the kernel's table of sockets is read. With a connection that Podman has taken and that is still open, or a container, it goes on. Without one it is killed: a call that came in the meantime has not been taken, waits in the socket's queue, and starts the next engine. A client that stays connected with no container keeps the engine; it is looked at again after twice as long each time, an hour at most.

While there is no engine the unit is still active, `list` says `stopped`, and the file `idle-<id>` beside `why-<id>` says which of the two it is.

**Dev mode off** ends every engine at once, with all its containers, and none starts again until it is on. The account's file is watched (inotify), no timer. Records and stores stay. "Not known" ends nothing and begins nothing.

**Another network of the person's.** The holder writes which network it has to `$XDG_RUNTIME_DIR/rouge-person-net/network`. An engine in another one ends; `why` says so, and the next call starts one in the new network. A holder that comes back with the same network changes nothing.

In these two cases the unit ends, so the calls that wait are closed.

### Asked before it is ended

A `stop` (and `remove`), a sign-out, a restart and a shutdown send SIGTERM to the engine's process (`KillMode=mixed`). It asks what runs in the containers to end, and kills what is left after 10 s. Dev mode going off and another network wait for nothing. An engine that ends because nobody uses it has no container that runs, so nobody to ask.

1. What was run in the main container (`run`, `exec`, the sessions) gets SIGTERM. A container's stop signal does not reach these. At a terminal a program gets SIGHUP too; one that catches only one of the two is sent that one alone, so that the other does not end it before it has saved; a shell (at a terminal, taking no SIGTERM) is hung up on only when nothing else runs in its terminal session, after 4 s at most, as its end hangs up on those. What is stopped (`Ctrl+Z`) gets SIGCONT with its signal, so that it hears it.
2. Once that has ended, or after 5 s, every other container is stopped with its own stop signal.
3. The main container holds only `sleep`, so it goes with the engine.

**At a sign-out** the account service sends SIGTERM to every process of the person at once and kills after 5 s ([procs.rs](../../accounts/src/procs.rs)). That is all the time there is, and a container gets SIGTERM, not its own stop signal. The main container's `sleep` ignores SIGTERM: were it to end, everything run there would be killed with it. The sign-out goes on as soon as the programs have ended.

A main container that was made before this does not ignore it, and what was run in it is killed at once.

**Not yet:** the graphics card (its description is not in the view).

<a id="kept"></a>
## The home, Homebrew and Rebuild

(T3153.) The home of the user that commands run as (`/root`; the record's `home`) and `/home/linuxbrew` are not in the main container: they are the folders `home/` and `brew/` of `kept/` beside the record, mounted into it. Everything else of the environment is in the container. **Stop** keeps everything; **Rebuild** keeps the two and the folders; **Remove** keeps only the person's folders.

**Filling them** (`src/env/kept.rs`). That `kept/` is there is the word that it is the truth: it is never emptied, replaced or removed but by Remove. Without it the container is the truth. At its next start a short container (`rouge-fill`, no network) of the image copies the image's home and `/home/linuxbrew` into `kept.new/home` and `kept.new/brew` with `cp -a`; that is written to the disk (`syncfs`), and one rename makes `kept.new` into `kept`. Nothing of an image is followed on the computer. An environment from before T3153 is moved the same way, from its stopped container kept as an image; one that runs is moved after its next Stop. A move that is cut off at any step starts over, and only `kept.new` is ever thrown away. Where the copy fails (no room for a second copy, say) the environment starts as before, cannot be rebuilt, and is tried again at the next start. For an image with no `cp` a file `not-kept` says so: all stays in its container. Should `kept` be there and be no folder, or not be looked at, the environment does not start and nothing is deleted. A `home/` or `brew/` that someone removed from `kept/` is made again, empty.

**Remove** renames the environment's folder to `gone-<id>`, which is when it is gone, and `rouge-env sweep` deletes it after that in the person's user namespace, where files of other users of a container can be deleted. No link is followed and no depth is too great. A sweep that was cut off is taken up by the next `remove` and by the next start of the service.

**Rebuild** (`src/env/rebuild.rs`, the `Rebuild` of the sessions' socket) makes the main container anew from the newest build of the name in the record; the release does not change. The old one is usable through the first two steps:

1. `fetching`: the newest build is downloaded, also on a metered line, as the person asked.
2. `making`: a second container, `main-next`, is made with the same mounts and started, which shows that it runs. It mounts the folders that the running engine was started with.
3. `exchanging`, about a second, with the environment's lock: its sessions are ended as `EndSession` ends them, the old container is stopped, renamed `main-old`, `main-next` is renamed `main`, and the old one and its image go where nothing else is made of it. The containers that the person started, their images and volumes stay and keep running.

A failure in the first two steps changes nothing. One in the exchange gives the old container its name back and starts it; its sessions are gone. An end at any step (a power cut) leaves the old one before the second rename and the new one after it: what is left over is put right before the main container is next used (`leftovers`). A rebuild is not resumed. Its state is `rebuild-<id>` in the runtime folder, and why sessions ended is `ended-<id>`; both go at the next Rebuild, Stop or sign-out. While one goes on, `SetFolders` is refused, `Stop` and `Remove` cancel it, and it does not end an engine for other folders.

`can_rebuild` is read from the record and the disk alone: `kept/` there, and an image with a registry (not `localhost/`, not a short name).

**A system that is rolled back** to one from before T3153 cannot start an environment that has moved: the folders that its container mounts are not in that engine's view. Nothing is lost, and it starts again on the newer system.

## The images

The file `/usr/share/rouge-environments/image` ([image](image)) lists the images that a new environment can start from, and nothing else names one. After its header line, `rouge-environment-image 2`, a line `ID IMAGE NAME` for each, in the order to show them, and one line `default ID`. A line `past IMAGE NAME` keeps the name of an image that is no longer offered (T3115). `ID` is small letters, digits and `-` and lasts; `IMAGE` is the full name with its registry, any registry, ending in a tag or pinned as `@sha256:...`; `NAME` is what a person reads, with its version. A file that is not exactly that, one of before (header 1) among them, is not read: `Images` and `Create` are then `failed`, the log says why, and the environments that exist are listed and work as before.

`Images` gives the list, and as `past` the names of the images of before, for the environments that were made from one: never offer those. `Create` takes one of its ids as `image`; left out, the default, which the [first environment](#the-first-environment) starts from too. An id that the list has not is `Refused("image")` and nothing is made. A record keeps the full name: a later change of the list touches no environment, and an environment's image does not change. **Which one is the default is not decided**; Debian is the proposal (T2867).

The list, with what was tried of each image (arm64, real containers through the test's way; [spec 43](../../../specs/43-dev-environments.md), "Images"), is in the spec. The images are pulled with no account: their registry publishes no limit for that.

## The apps that can be linked

`Apps` gives the ids of the installed apps, of every installation (the image's, the system's, the person's), whose package asks to talk to `org.freedesktop.Flatpak` on the session bus (`talk`, or `own`, which the ceiling cuts to talk): the apps to offer for a link. It is the package's own metadata (`flatpak info --show-metadata`, the install that `Link` looks at), so what a person's override grants or takes away does not change it. That is not the whole of what decides elsewhere: the bus filter (patch 0021) takes the merged permissions, so an app that only an override grants can also ask, and `Link` takes any installed app.

**The download starts when the environment is made** (T2986; spec 43 section 1): by `Create` and for the first one. A metered connection (the network service's `/run/rouge/network/state.json`; what cannot be told is not metered) starts nothing by itself, and `List` says `waiting` with reason `metered` while it is one. A session asked for, `Fetch`, `rouge-env run` and a linked app's command download on any connection. An environment of `rouge-env create`, or from before, is downloaded at its first use.

`NewSession` starts the download where it does not go on, and says `preparing`; `List` says `waiting`, `fetching` with the bytes so far, `ready`, or `failed` and why (`no_network`, `disk_full`, `not_found`, `broken`, `failed`). The download is one call to the engine's compatibility API, in a thread of `serve`, which keeps what runs in its memory; `$XDG_RUNTIME_DIR/rouge-environments/fetch-<id>` says that one is wanted now, or why it failed. A `fetching` that has received nothing for 15 seconds, while bytes or the registry's answer are awaited, has the reason `no_network` until bytes come again (T3010); a layer whose file in the engine's temporary folder has its whole size is not awaited, as the engine says nothing while it unpacks. The 15 seconds count anew after a sleep of the computer. After two minutes of that the service closes its connection to the engine, which ends the engine's pull, and asks anew: a connection that died says nothing, and Podman has no time limit of its own for one. A pull that had bytes and fails for lack of network is asked for again after 10, 20, 40 and then every 60 seconds, still `fetching`; the wait is ended by `Stop`, `Remove`, dev mode going off and sign-out, and wakes for nothing else. The engine stays running meanwhile, idle. Ten minutes after the last byte (or after the start, with none) the download ends as `failed`, `no_network`. A download that began on a line that was not metered pulls nothing anew once it is: it ends at that point as `failed`, `no_network`, stays wanted, and a `List` tries it again once the line is not metered (while the line is metered, `List` says every wanted download that failed for `no_network` as `waiting`, `metered`); one that began on a metered line was asked for and goes on. The service's ten minutes with no line from the engine now apply only while nothing is awaited (unpacking). The image is there only once the engine says so, and `image-ready` beside the record is written then; a running engine that does not have it takes that file away again. A record whose image never arrived has no container: nothing is half made. `Stop` ends a download. `rouge-env run`, and a linked app's command, wait for the image instead.

**What is tried again by itself** is said by `fetch-wanted` beside the record (`new`, then `tried`). It is written when a new environment is made and when any download starts, and removed once the image is there, at `Stop` and `Remove`, and when a download ends in any way but `no_network` (dev mode going off too). So a download cut with its `serve` keeps it. One that ended with `no_network` is also tried by a `List` a minute or more after it ended, by the same rules. `serve` tries all that have it once, when it starts; a `List` or `Create` tries those still `new`; neither on a metered line or with dev mode off. What a start of `serve` finds on a metered line is `new` again, so a download that waits for the line, as one with no network, starts by itself at the next sign-in, the next start of `serve` or the next `List` on another line, whichever is first, and not at the moment the line changes. `rouge-environments-first.service` asks `serve` for a `List` at the sign-in where something is wanted, which starts it. Nothing watches the connection, and no timer runs but the waits within a download. `serve` stays until sign-out, as before, and an engine ends five minutes after its download, as after any use.

## The first environment

Turning on development mode makes one, `Development`, of the folder `~/files/Projects`, once. `rouge-environments-first.service` (`rouge-env first`) starts at each sign-in, watches the account's file until the mark is there, and ends; where the first one was made before, it ends at once. (A `.path` unit misses a change that comes while its service runs, seen with systemd 259.) `List` does the same first, so that whoever lists right after the switch has it. Making it needs no network; its image is downloaded [from then on](#the-images).

The mark that it was made is `~/config/environments/first-made`: beside the records, so it lasts as long as they do, per person, and removing an environment or turning the mode off does not touch it. A person who has environments already, or who made one themselves, is given none. Where `~/files/Projects` is a file or a link, none is made and it is tried again another time.

## Settings' calls

`Images`, `Create`, `Rename`, `SetColor`, `SetFolders`, `Stop`, `Remove`, `Fetch` and `Apps` ([com.rougeos.Environments.varlink](com.rougeos.Environments.varlink)) are for the person's own programs outside a sandbox, as Settings is (a program of the system, `app-com.rougeos.Settings.service`): they need no permission. The Terminal has `List`, `Sessions`, `NewSession`, `EndSession` and `Attach` and every other call is `not_allowed` to it, links included. `List` also says `dev_mode`, whether development mode is on for the person's own account, left out where the service does not know it: an empty list alone does not tell an account with it off from one whose last environment was removed (T3047).

**A color each** (T2951). `List` gives every environment one of `red`, `orange`, `yellow`, `green`, `teal`, `blue`, `purple`, `pink`; the service knows the words only (one place, `src/env/record.rs`), and the shades are the desktop's. A new environment, the first one too, gets a random one that no other of the person's has, while one is left. `SetColor` changes it: the record alone, so sessions, links, folders and engines are not touched. A record with no color, or with a word that this version does not know, reads as one worked out from its id, and nothing is written.

## Sessions

Terminal sessions that go on when their window is closed (T2354; [spec 43](../../../specs/43-dev-environments.md), section 4). The interface is [com.rougeos.Environments.varlink](com.rougeos.Environments.varlink): `List`, `Sessions`, `NewSession`, `EndSession`, `Attach` and `Watch`, at `$XDG_RUNTIME_DIR/rouge-environments/sessions.sock`. Answered are the person's own programs outside a sandbox and, of the apps, the Terminal alone ([below](#the-terminal-in-its-sandbox)), which has those calls only. Every other caller gets `Refused("not_allowed")` as soon as it connects, before anything it sends is read, and the connection is closed.

| Part | What it does |
| --- | --- |
| `rouge-environments-sessions.socket`, `rouge-environments-commands.socket` and `-sessions.service` (`rouge-env serve`) | Lists, starts and ends sessions, passes a window's frames on, and runs linked apps' host commands. It may be restarted at any time (a command running then loses its end of the line). It reads no terminal output |
| `rouge-session`, one for each session | Runs inside the main container, mounted read only at `/run/rouge-session`; static, so any image can run it. Holds the terminal and the shell (`bash` where there is one, else `sh`, as a login shell) and reads what the program writes whether a window is there or not |
| `run-<id>/sessions/` | The holders' sockets, `/run/rouge-sessions` in the container. Emptied at each start of the engine |

**Spec 43 chose zmx as the holder; this is one of ours in its place for now**, as zmx needs a Zig toolchain in the build (D468). The frames between a window and the holder are what the Terminal sees, so another holder can take its place.

**What comes back** is the program's own output, not a picture of the screen, read as a terminal reads it and kept only where it is known (`src/session/screen.rs`): text, cursor movement and editing, colours and styles, modes, the title, the palette's colours, links, the working folder, the shell's marks of prompts, and what a program said of itself (its status records, OSC 7501, and its progress, OSC 9;4; where the oldest output is cut off, the last of each, 16 records at most, and that a command runs). **A window that attaches gets nothing else from before:** no pictures, bell, notification or clipboard, no change of its window's size, place or state, no query, and nothing that is not on that list; live output afterwards is passed whole. One that attaches in the middle of a sequence sees its rest as text. A title, a palette or a mode comes back only as far as the output that set it is kept: what was set on a full screen that was left, but for its private modes, is not; nor, where the oldest output is cut off, is a title, a palette's colour, insert mode or anything else not named below. Kept: 4 MiB of the normal screen and 1 MiB of the full (alternate) one, which therefore takes nothing from the history. Both are counted in bytes, not lines: output with a colour of its own for every letter comes back with fewer lines. Of a full screen that was left, only the entry, the leave and the modes set on it are kept. Where the oldest output is cut off, the modes, scrolling region and colour it had set are set again. A window of another width than the one the output was written for wraps it differently, unless it asks for the sizes. The folder a session is listed with is the environment's first one now (left out where it has none): after `folders` changed it, a session made before the engine's next start may run in another.

**The sizes** (`Attach` with `sizes: true`; T2917). The holder marks each change of size where it told the windows of it, among the output, and in the replay gives the size before what was written at it, so that the window's terminal resizes and reflows as the one that stayed open did. The first size is the one `NewSession` was given: a guess there is what the program's first output was printed at, and is replayed as that. A change while the full screen is shown is kept with that screen, which the normal one is resized with; leaving it keeps only the size it came to. Sizes with no output between them are one. At most 512 changes are kept for each screen (each costs the window 1 to 1.4 ms at 10,000 lines, so 0.7 s at the worst), apart from the output's room: about 120 drags of a corner, since a shell draws its line anew at each size on the way. Beyond that the oldest goes, and the output before it is read at its size: a size missing among the newest breaks the lines on the screen (T2916; until then 64, without those where least was written). **What remains:** the program takes a new size a moment after the windows are told, so what it was still printing for the old one is replayed at the new one; where output was cut or changes were dropped, the first lines of a stretch may wrap otherwise; a replay is never a picture, so a terminal that reflows differently at once than over time would differ. A window that does not ask gets one size, the one in force. A holder from before this takes the helper's question for one it does not know and closes: the helper then asks as before.

**Limits.** 32 sessions an environment, 8 windows a session. A program writes no faster than the slowest window reads; once more than 1 MiB waits for a window, the program waits until less than half a MiB does, and a window that has not come down to that in 10 s is dropped, however little by little it takes, and attaches again (a whole replay, some 5 MiB, is made up in that time at half a MiB a second). With no window, nothing holds it back, and nothing does once the holder has been sent SIGTERM. These limits are where taking stops: one piece more (64 KiB) can lie beyond them. A large paste reaches the holder in pieces, and each counts as typing where the size is settled. When the program has ended, a window has 10 s to take the last output and its end. The holder and the programs are in the engine's unit (`app.slice`), so they are paused and ended as an app is.

**What a terminal has to do.** Treat all output as untrusted. From the size in force to the end of the replay, only draw: answer nothing and act on nothing (the interface, `Attach`). Answer a program's queries afterwards (they come live to every window: with two windows the program hears two answers).

**What ends a session:** its program; `EndSession`; the environment stopping; dev mode going off; the person's network being replaced; a sign-out. An ordinary end of the program ends the session at once, as in any terminal. `EndSession` hangs up on every process of its terminal session, and 2 s later kills what is left. Where the program was ended by a signal, or ended after the holder was sent SIGTERM (a stop, a sign-out), the terminal stays until the rest of its session has gone, 10 s at most. What a window sent last is still passed to the holder after the window has gone, for 10 s at most.

**At a stop or a sign-out** a program in a session is asked as any program in the main container is ([above](#asked-before-it-is-ended)); at a sign-out every process is also sent SIGTERM by the account service, so one that saves only at SIGHUP is ended there, as outside an environment. The holder takes no SIGTERM or SIGHUP, so that a program that is asked to end can still write to its terminal. Where a stream stops with no end of the program and the engine left why, the last line says it.

A main container made before this has no holder in it: it is made anew at its next start, as for other folders, and until then `NewSession` answers `restart_needed`.

### What tells of a change

`Watch` (T3127) answers at once and then after every change of what `List`, `Links`, `Requests` or `Images` answer. The one thing that says "something changed" is the file `$XDG_RUNTIME_DIR/rouge-environments/requests`, replaced whole: Settings may watch it, and `Watch` is the same news for a program that cannot, as the Terminal in its sandbox (`src/env/watch.rs`).

- **Who replaces it:** whoever changes something of ours: this service, `rouge-env` by command, and an environment's engine as it starts, ends for want of containers, fails or is stopped.
- **What nobody of ours makes,** the service looks at while it runs and replaces the file for: Developer Mode and a metered line (`/run/rouge`), an app installed or removed (the `.changed` file of the person's Flatpak installation), a session that began or ended (its holder's socket comes or goes), and how far a download is, with the silence of one that waits for the network. The installations for the whole computer are not watched: `Links` and `List` can name an app of the image's own one, which changes only with the system, and nothing else is installed for the whole computer ([apps.md](../../docs/apps.md)). How far a download is replaces it at most once a second (before T3127, not at all while bytes came); every other change is told at once, also while a download runs, as is its end and its waiting for the network. What the teller itself finds of sessions is at least half a second apart, and so are changes of the account's file: the first at once. A session that a call made or ended counts among them, so one that ends by itself within half a second of it is told at the end of that half second.
- **With nothing written in the folders it watches and no download running, nothing wakes.** One thread, the teller, waits on inotify; each `Watch` waits on its own wake and its caller's connection. The folders of sessions have a queue of their own, which is not listened to for half a second after each look. The only clocks are the 50 ms that gather changes into one answer, the half second, and, only while a download runs, its second and the moment at which it counts as silent. A write of the network's file that changes no answer, for the signal's bars say, wakes the teller and no `Watch`; the account's file is written only when it says something else, and each such write is told.
- **Not told:** a program that ends in an environment and is no session's (`restart_needed` may stay true until the next change), and a holder that was killed from inside its environment (`List` leaves it out at the next read).

### The Terminal in its sandbox

The Terminal is an app of this image and runs in a sandbox as every app does (T2722). It opens `$XDG_RUNTIME_DIR/rouge-environments/sessions.sock`, the same path as outside: its sandbox has a runtime folder of its own with this one file in it.

- **Which app that is** stands in the image: the id in `/usr/share/rouge/flatpak/terminal`, `com.rougeos.Terminal`. It has to be one of the ids [kept for the image's own apps](../../docs/apps.md), so that no app from a source can have it, and no developer's build can use it. It also has to run the image's build: what is mounted at and under `/app` and `/usr` in its sandbox is out of the image's own installation, but for the two things that Flatpak itself puts there (the computer's time zones and the empty folder for the graphics drivers). When either file or the mount lists cannot be read, no sandboxed app is answered (`rouge_peer::is_image_app`, as for Software).
- **The app asks for the socket** in its metadata, `filesystems=xdg-run/rouge-environments/sessions.sock:ro;`. The image grants it to that id, and gives it in an override of the app's own, which gives nothing of the person's folder ([flatpak-ceiling.md](../../docs/flatpak-ceiling.md)).
- **The socket's file is one.** When the sessions' socket unit is stopped and started by hand, a Terminal that is open has the old file and must be opened again.
- **What this trusts.** The Terminal can type into every session of every environment of the person's and start new ones. What a program in an environment prints reaches it as it is: it treats all of it as untrusted ([above](#sessions)).

**Not yet:** the list of ended sessions and their cause (spec 43, section 2); saying anything to Settings.

## Tests

- `os/tests/environment-engine.py`, on a Linux machine with real rootless Podman and `sudo` (not part of the image suite yet): `sudo python3 -I os/tests/environment-engine.py FOLDER`, where `FOLDER` holds `rouge-env`, `rouge-person-net` and `rouge-session` built for it (`rouge-session` static: `cargo rustc --release --bin rouge-session -- -C target-feature=+crt-static`). EE29 to EE35, EE38 and EE39 are the sessions; EE40 is a linked app's commands. EE41 is no desktop socket in an environment. EE42 to EE48 are the first environment, the download (from a registry that the test serves) and Settings' calls; EE49 is the list of images and EE50 is `Apps`. EE42, EE43 and EE51 are the download from the making on. EE52 is folders changed while an engine runs. EE55 and EE56 are a download that receives nothing and one that loses its network (T3010). EE53 is the person's account name and EE54 a linked app's terminal that is gone (T2988). EE59 is an environment with no folder (T3152). EE60 to EE62 are the [kept home and Homebrew](#kept) and Remove (with `BIG=1000000`, Remove of a million files), EE63 to EE65 the move of an environment from before, EE66 to EE68 Rebuild, and EE69 a start where every small file but the record is gone. EE65, EE68 and the held steps of EE67 need `rouge-env-cuts` in `FOLDER`: `rouge-env` built with `--features cuts`, which ends or holds it at a named step and is in no build that ships. EE57 and EE58 are `Watch` (T3127): the second goes through each thing that changes an answer.

- `cargo test` here: the copies and the watch, what counts as an answer on the socket; what is replayed, who sets the size, the holder run with a real shell (`tests/session.rs`: in `.github/workflows/environments.yml`, not in the image's build), and what the service passes on.
- `os/tools/service-check`: it alone may install the bus file of `org.freedesktop.Flatpak`, and every image is checked for who is named there.
- F32, in the image (`os/tests/flatpak-guest.py`, `environments`).
