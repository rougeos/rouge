# Adding a service

A service is a program that runs on its own on Rouge, for the whole machine (a system service) or for one person (a per-user service), and that other programs talk to. This page is for a team that brings one, for example a service that integrates with another vendor's devices, without the OS team in the loop. It says where your files go, how your unit is written and why each line is there, where your state and secrets live, how you learn who is calling, what test you bring, what review you pass and what the build checks.

The worked example is `rouge-example`, the skeleton: a system service and a per-user service that exercise every part of this page. Copy it. Its source is `os/services/example/`, its element `os/elements/services/example/example.bst`, its files `os/files/services/example/`, its test `os/tests/service-guest.py`. Task T213.

## Where your files go

| Where | What | Who changes it |
| --- | --- | --- |
| `os/elements/services/<name>/` | Your BuildStream element(s) | You |
| `os/files/services/<name>/allowed-paths` | Where your elements may install files, one pattern a line | You |
| `os/files/services/users` | One line for your system user, with its number | The OS coordinator, at your request |
| `os/elements/oci/test/stack.bst`, later `oci/stack.bst` | One line that takes your element into the TEST/dev image, later into the product | The OS coordinator |
| `os/tools/own-elements`, `os/files/product-absent` | One line each: the list of our own elements, which the run's first minute checks, and, while the service is TEST only, the list that keeps it out of the product | The OS coordinator |
| Your repository | Your source, tests of your own, your README with its threat list | You |

Your source stays in your repository. Your element fetches it at a pinned commit and vendors its crates with our `cargo-vendor` source ([cargo-source.md](cargo-source.md)), as `rouge/compositor.bst` does:

```yaml
sources:
- kind: git_repo
  url: github:<org>/<repo>.git
  track: main
  ref: <commit>
- kind: cargo-vendor
  manifest: <path>/Cargo.toml
  ref: <digest>          # written by: os/tools/bst source track services/<name>/<element>.bst
```

Your repository must be public: this one is, and so is its CI. The skeleton is ours, so its element takes its source from this repository by path; that is the only difference.

Your service and its user are `rouge-<name>`; its elements are in `os/elements/services/<name>/` (subfolders allowed), its list in `os/files/services/<name>/allowed-paths`, and `<name>` must not be another service's name followed by `-` (the skeleton is `rouge-example`, its folder `example`). Install only regular files, folders and relative links that stay inside what you may install (a `.wants/` link is exactly `../<unit>`), with no set-uid or set-gid bit and no file capability:

- programs under `/usr/libexec/<service>/`;
- units named `<service>.*` or `<service>-*` (`.service`, `.socket`, `.timer`) in `/usr/lib/systemd/system/` and `/usr/lib/systemd/user/`, and their links in `sockets.target.wants/`, `timers.target.wants/`, for a service that stops with the machine area `rouge-machine-area.service.wants/`, and for user units only `default.target.wants/` and `graphical-session.target.wants/` (a `.service` or `.socket`). A `<service>-*.path` too, for a person's units only and with nothing but `PathChanged=` and `Unit=`: a service that a person's change starts needs no process that waits for it, and the other conditions start it again for as long as they hold. A system service runs as `User=<service>`; no unit has `Alias=`, `Also=` or `RequiredBy=`; `WantedBy=` names only those targets; a socket listens only under `/run/<service>/`; `Service=` and `Unit=` name only your own units;
- `/usr/lib/sysusers.d/<service>.conf`: only `u` and `g` lines for your user, with its registered number (`u <service> N` or `N:N`), no home folder (`-` or `/`) and no login shell (`-` or a nologin);
- data under `/usr/share/<service>/`, licences under `/usr/share/licenses/<service>/`.

No tmpfiles.d file and no D-Bus policy: `StateDirectory=`, `RuntimeDirectory=` and a Unix socket do the skeleton's work. A service that needs one asks, and the rule grows then, with a check of that file's content. Your name must not be, or start, a name the base already uses (the `reserved` lines of `os/files/services/users`).

`os/tools/service-check` holds that bound; your `allowed-paths` narrows it to what you use. It is a lint against mistakes, not the security boundary: the boundary is the review every service gets before it merges (both outside readers; see "Review"). Nothing goes in `/etc`: on Rouge `/etc` is an overlay in memory over the image's own, rebuilt at every start.

## The system unit

Start from `os/services/example/units/rouge-example.service` and its socket. It scores 0.7 ("SAFE") in `systemd-analyze security` on our image; the account service, which must act on the host's mounts and devices as root, scores 7.6. Take a line away only when your service cannot work with it, and say why in a comment beside it. Each line:

| Line | What it stops | What breaks, if you need it |
| --- | --- | --- |
| `User=`, `Group=` (your sysusers user) | Everything root could do | Nothing a service of this kind needs |
| `CapabilityBoundingSet=` (empty), `AmbientCapabilities=` (empty) | Any capability, even through a set-uid program | A service that must mount, change owners, signal others' processes. If you need one, you are a privileged service (see "Review") |
| `NoNewPrivileges=yes` | Gaining rights through set-uid files or file capabilities | Running set-uid helpers (you should not) |
| `ProtectSystem=strict` | Writing anywhere but your state, runtime and cache folders | Writing elsewhere: declare `ReadWritePaths=` and say why |
| `ReadOnlyPaths=/run`, beside `ProtectSystem=strict` | The run folder is read-only but for what the unit names | Your `RuntimeDirectory=` stays writable by itself. Anything else your program writes under `/run`: one exact `ReadWritePaths=` line, with why. Connecting to a socket there needs no line. The build checks this one (below) |
| `ProtectHome=yes` | Reading people's folders | A system service that reads a user's files: it should not; have a per-user service do it |
| `PrivateTmp=yes` | Sharing `/tmp` with others (planted files, races) | Nothing |
| `PrivateDevices=yes`, `DevicePolicy=closed` | Device nodes | Hardware access: name each device with `DeviceAllow=` and drop `PrivateDevices` |
| `PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX` | The network | A service that talks to the network or to devices over it: drop the first two, add `AF_INET AF_INET6` (and `AF_NETLINK` for addresses and routes) and `BindReadOnlyPaths=/sys`, and say what it reaches |
| `PrivateIPC=yes`, `RemoveIPC=yes`, `KeyringMode=private` | System V IPC and others' kernel keyrings | Nothing |
| `ProtectKernelTunables`, `ProtectKernelModules`, `ProtectKernelLogs`, `ProtectControlGroups`, `ProtectClock`, `ProtectHostname` | Changing the kernel's settings, modules, logs, control groups, clock, host name | Nothing a service of this kind needs |
| `BindReadOnlyPaths=/sys`, beside `ProtectKernelTunables=yes`, in a service without `PrivateNetwork=yes` | Changing the kernel's settings under `/sys` | Nothing. The build checks this one (below) |
| `ProcSubset=pid` | `/proc`'s system files | Nothing |
| **Not** `ProtectProc=invisible` | It would hide other users' processes in `/proc` | With it, the caller check cannot read the caller's control group (measured: ENOENT), so every caller of another user is refused |
| `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `LockPersonality=yes` | Making namespaces, real-time scheduling, other execution personalities | Running containers or real-time audio: say so |
| `MemoryDenyWriteExecute=yes` | Memory that is both written and run | **Any JIT: Node, a JavaScript engine, LuaJIT, the JVM.** A service in Node must drop this line; it is then worth a sentence in your threat list |
| `SystemCallArchitectures=native`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources @aio`, `SystemCallErrorNumber=EPERM` | System calls a service has no use for | A call outside the set fails with EPERM: read your journal, then add that call by name. `@aio` is the asynchronous calls, the older ones and io_uring's three: a program that needs the older ones refuses `io_uring_setup io_uring_enter io_uring_register` by name instead, and says why in a comment. The build checks this line (below) |
| `UMask=0077` | Files that others can read | Nothing |
| `LimitCORE=0` | Core dumps of a process that holds secrets | Debugging by core dump |
| `MemoryMax=`, `TasksMax=` | A runaway or a flood taking the machine | Set your real numbers and say how you chose them |
| `MemorySwapMax=0` | A service at its `MemoryMax=` going on into swap. Without this line the limit ends nothing: what is over it is swapped out, the service and its callers slow down, and the flood goes on (seen on the desktop's portal service, T340) | A service that keeps much memory it rarely reads. Say so, and give it a real number |
| `Restart=on-failure`, `RestartSec=1`, `RestartSteps=3`, `RestartMaxDelaySec=5`, `StartLimitIntervalSec=0` (the last in `[Unit]`) | A service that died staying down, or being tried every second for ever. All go together, in a per-user unit too: without the last, five quick failures leave the service **and its socket** down until the next start of the machine, or the next sign-in (see "A start that fails") | After three failures the tries are 5 seconds apart |
| For a socket with `Accept=yes` (a process for each call): `PollLimitIntervalSec=1s`, `PollLimitBurst=`, `TriggerLimitIntervalSec=0` | A burst of calls closing the socket until the next start: systemd's own trigger limit does that at 200 in two seconds, refused calls counted. With these a burst waits a second (`rouge-apps-rules.socket`) | |
| `StateDirectory=rouge/area/services/<service>`, `StateDirectoryMode=0700` | (Where your state lives; next section) | |
| `Requires=`/`After=rouge-machine-area.service`, `AssertPathIsMountPoint=/var/lib/rouge/area` | Starting before your state can be read, or with the area not mounted: the area's service can be active with nothing mounted, and your state folder and a new secret would then go to `/var`, in memory (seen; the dependency alone did not stop it). The assert is checked before systemd makes any folder | A machine with no TPM has no machine area: your service does not start there |

Five traps measured on our image:

- **Temporary files of an interrupted save stay.** `rouge_peer::state` writes `.NAME.PID.N.tmp` first; a crash or a kill between that and the rename leaves it in your state folder, never read and never removed. Harmless and small; a service that saves often and large removes its own at start.
- **`DynamicUser=yes` and `RestrictSUIDSGID=yes` break `openat2`**: systemd implements both with a seccomp filter that cannot see `openat2`'s flags, so every `openat2` fails with ENOSYS (measured). `openat2` with `RESOLVE_BENEATH` is how you open a path inside a folder safely, so these two lines are out; `NoNewPrivileges=yes` and `UMask=0077` stand in for most of what they give. A dynamic user would also change at each start.
- **`ConfigurationDirectory=` in a user unit fails** (exit 241): the manager has no `XDG_CONFIG_HOME`, on purpose (see "The per-user unit"). Settings of a per-user service are files in its state folder.
- **`PrivateUsers=yes` maps every caller to nobody.** It raises the `systemd-analyze security` score, and inside it every other user's ID is the overflow ID 65534: the socket's credentials then name nobody, and the caller check refuses or misnames everyone. Leave it out.
- **Your socket's folder must not be your `RuntimeDirectory=`.** systemd deletes the runtime folder when the service stops, and the socket with it; the socket unit then still says "active" but nobody can connect (measured). The skeleton's socket is in `/run/rouge-example/`, its runtime folder (if it had one) would be `/run/rouge-example-run/`.

**Socket activation.** Give your service a `.socket` unit and link it into `sockets.target.wants`. The socket exists from the start, its mode is in a file a reviewer reads, and the service starts at the first connection. Take it with `rouge_peer::listen_activated()`, which checks it, marks it close-on-exec and removes `LISTEN_*` from the environment. One socket is enough when every call decides from the checked caller, never from the socket's mode: the skeleton serves `Count()` (people and root) and `Reset()` (root only) on one socket at 0666, and `Reset()` asks `rouge-peer` who called. A second socket at 0600 for root-only calls keeps everyone else from reaching that code at all; use one when the root-only part is large or risky.

**A start that fails** must cost next to nothing, and the service must be there again once the reason has gone, with no new start of the machine. In the socket, for a service with one process (no `Accept=yes`):

```ini
[Socket]
FlushPending=yes
TriggerLimitIntervalSec=0
```

and, in its service, where it has a `Restart=`, `RestartSteps=` and `RestartMaxDelaySec=` as above (at most 10 seconds). The build checks both (`check_socket_starts` in `os/tools/service-check`).

Two kinds of failure are different. A program that fails is tried again by `Restart=`, and the steps make those tries rare. A start that fails before the program runs (a unit it `Requires=` failed, an `Assert...=` did not hold) is not a failure that `Restart=` knows: the caller still waits at the socket, so systemd starts the service again at once. `FlushPending=yes` closes the waiting connections when a start fails, so each call costs one try, and nothing bounds how often one comes. So such a unit, and each unit of ours that it requires, waits for a pause:

```ini
[Unit]
Wants=rouge-start-gate@<unit>.service
After=rouge-start-gate@<unit>.service
```

The first start since the computer started passes at once, a later one a second on, so callers cause one try a second at most (the build checks it). A `Condition...=` that does not hold skips the start and is tried again the same way (73,000 calls and 80 s of processor time a minute), so the socket has the same line, or the service waits for the gate. A person's service has no gate: its socket carries the same condition, and it needs no assert and no required unit of ours. `RequiresMountsFor=` is not covered. A socket's `PollLimit*=` does not do this: its count starts anew at each failure. The caller sees its connection closed and calls again when it needs to; the first call after the reason has gone starts the service. No call is nothing tried. A connection that waited while the service failed, or while it was restarted, is closed too, so a client treats a closed connection as "not now".

**Your service must not exit by itself** (to save memory when idle, say): a call that arrives while it is ending is closed with it. In a trial of 200 calls to a service that exits after each, 29 to 75 were lost with `FlushPending=yes`, none without. None of ours does. One that must needs another form: ask.

**Keep the longest wait short.** systemd does not forget how often it started a unit again, however long it has run well since. With the longest wait at 30 seconds, the sixth crash since the computer started kept the next caller 30 seconds (measured; the first 1). A test that keeps a service down with a drop-in of a long `RestartSec=` sets `RestartMaxDelaySec=infinity` beside it: systemd shortens a `RestartSec=` over the longest wait to that wait.

Measured with the image's systemd 261.5 in a container, one minute each, a caller that waits (or, where it was turned away, calls again every second). Processor time of the whole container, the trial's Python service included (rows with `RestartSteps=` in the upper part: to 60 seconds):

| Socket and service | The program fails | A required unit fails | An assert fails | Comes back by itself |
| --- | --- | --- | --- | --- |
| No setting (systemd's own limits) | 5 s, 47 starts | socket off for good | socket off for good | only the first |
| `TriggerLimitIntervalSec=0` | 5 s | 59 s (one core) | 59 s | yes |
| The socket `BindsTo=` or `RequiresMountsFor=` the area | n/a | socket never starts, or 60 s | 60 s | not with `BindsTo=` |
| `PollLimitIntervalSec=10s`, `PollLimitBurst=5` | as above | 60 s and more: the count starts anew at each failure | the same | yes |
| `TriggerLimitIntervalSec=10s`, `TriggerLimitBurst=5` | as above | socket off for good | socket off for good | no |
| `RestartSteps=` to 60 seconds, no `FlushPending=` | 1.4 s, 6 starts | 59 s | 59 s | yes |
| **The form above** | 1.1 s, 14 starts | 0.8 s, 59 calls | 0.2 s, 60 calls | yes, at the next call |

With the skeleton's own hardened unit and a program that fails, a minute of tries costs 3.2 s (45 starts) at one a second and 1.2 s (13 starts) with the steps.

On the TEST image (row `SV17`, a hosted x86_64 virtual machine, the skeleton's start made to fail by a drop-in's `ExecStartPre=`), called without pause for 64 s: 15 starts and 1.7 s of processor time, every call closed unanswered; with the cause gone one call was answered after 5.3 s, the socket never stopped. With `RestartSec=0` and `RestartSteps=0`: 757 starts and 67 s in a minute.

Stopped before the program (image 28, an aarch64 virtual machine with 2 processors, called without pause for 60 s): an unmet assert 71,000 tries, 71 s of processor time and 74 MB of journal; a failing required unit 190,000 calls, 97 s and 182 MB. With the pause: 59 and 89 tries, under 1 s and 0.7 MB.

A socket with `Accept=yes` needs only `TriggerLimitIntervalSec=0`: a failed start takes its connection with it. A socket that is meant to start once (`rouge-x11@.socket`) keeps its own limit.

**Who it runs as.** A fixed system user, in `/usr/lib/sysusers.d/<service>.conf` **with its number**: `u rouge-example 850 "Rouge example service" / -`. Ask the OS coordinator for a number in `os/files/services/users` (range 850 to 899). System users are made when the image is built, and sysusers gives out numbers in the order of its files: a number left to it can move at an update, and every file you own would then belong to someone else. Your service owns no file outside its `StateDirectory=` (systemd keeps that folder's owner right; nothing keeps any other's). Root, or a user with `AmbientCapabilities=`, only if the service must act as root: that makes it privileged.

## The per-user unit

Start from `os/services/example/units/rouge-example-user.service`. **With `PrivateNetwork=` or `PrivateIPC=`, give the unit one command and no `ExecStartPre=` or other `Exec` line:** a person's manager makes those namespaces in the first command's user namespace, the second cannot join them, and systemd then runs it without them, with only a warning in the journal (seen, T919; have the one program check and then exec the other, as `os/services/x11` does). It is a user unit, run by the person's service manager as the person. A service with nothing else, no system half, has no user and no number: its line in `os/files/services/users` says `person` where the number stands. Its socket is `%t/<service>/<name>`, which is `$XDG_RUNTIME_DIR/<service>/<name>`, the person's alone (`SocketMode=0600`, `DirectoryMode=0700`); it checks each caller all the same, since a sandboxed app that was given the folder is the person too. The same lines apply but `User=` (it is the person), the capability lines (a person has none) and the kernel lines a user manager cannot set; the user manager runs it in a user namespace of its own so `ProtectSystem=strict`, `ProtectHome=read-only`, `PrivateTmp` and `PrivateDevices` work (measured). Keep `LimitCORE=0` and `SystemCallFilter=~@privileged @resources @aio` there too: it holds the person's secret, and inside its namespace it has capabilities. Put it in `session.slice` (`Slice=session.slice`), with the desktop's own helpers (spec 32): what is in `app.slice`, the default, is taken for an app, so it is paused when memory runs out and the person is offered to end it. The build refuses both, a second command in such a unit and a `rouge-*` service of a person's manager in `app.slice` or with no `Slice=` (`os/tools/service-check`, which reads the unit with its drop-ins and names the exceptions in `WITH_AN_APP`: the X server of one app lives with its app). Start it with `WantedBy=default.target` (or after `graphical-session.target`, spec 34) and a link in your element. **A user unit cannot be ordered on a system unit** (the user manager does not see them: `After=rouge-example.socket` in a user unit orders on nothing); your client finds the system socket there or fails, and says so.

**In a hardened unit of a person's, no file is root's.** That user namespace knows the person alone. Every other account, root too, shows as "nobody" (65534): `stat` says so of `/usr`, and of every process that is not the person's.

- So a check of "root owns this file" fails there, always. Flatpak's library makes one before it takes the image's rules (`os/docs/flatpak-ceiling.md`).
- Every option that needs a mount brings the namespace: `ProtectSystem=`, `ProtectHome=`, `PrivateTmp=`, `BindPaths=` and their like. System-call filters, `RestrictAddressFamilies=`, `RestrictNamespaces=` and the limits do not (measured, T807).
- Do not weaken the check, and do not take the mounts off the unit that speaks to the network. Ask the question in a small unit of its own without them, which closes the person's files to itself with Landlock before it reads anything: `os/services/apps/units/rouge-apps-rules@.service` does this.

`StateDirectory=<service>` in a user unit is `~/config/xdg/state/<service>`, inside the person's encrypted folder, and `CacheDirectory=` is `~/config/cache/<service>`. (Before T213 these failed with exit status 238: the user manager put them under `~/.local`, which a person's folder does not have.) The image gives a person's manager (user IDs 1000 to 60000; not root, not nobody) `XDG_STATE_HOME` and `XDG_CACHE_HOME` of the session, and nothing else of it, through a PAM line. **Not `XDG_CONFIG_HOME` or `XDG_DATA_HOME`, on purpose:** with them the manager would read units, drop-ins, `user.conf.d` and `environment.d` from `~/config/xdg`, and anything the person's programs wrote there would change what their session runs (tried, T255). Without them it looks in `~/.config` and `~/.local`, which cannot exist, so **the manager reads no unit from the person's folder**: the session is assembled from the image (and the runtime folder) only. A per-user service therefore ships its units in the image and does not use `ConfigurationDirectory=`: it fails (exit 241, the folder's root is read-only); keep the service's settings as files in its state folder. When the person's folder is not mounted (never signed in: no folder; signed out: an empty mount point, root's, 0700), their manager can still be started, by root or by lingering, and then a unit with `StateDirectory=` fails with 238 and nothing is written (seen; part `SV10` of the test). Never write at the root of a person's folder: it holds `apps`, `config` and `user` only (D25).

### The portal's front end

An app asks the portal (light or dark, the accent, the font, that the screen stays on, later the file dialogs) at `org.freedesktop.portal.Desktop`. Upstream's front end, `xdg-desktop-portal.service`, answers there and passes the question to a backend of the desktop's, today `rouge-portal.service` (T341), or, for a sandboxed app's own secret, `rouge-secrets.service` (T1536, `os/services/secrets/`). Which the front end asks is in the image's `os/files/services/portal/rouge-portals.conf`: `default=` names the two, so a portal that neither `.portal` file lists is refused at once, and the desktop adds one by listing it in its own. What to know before you build on either:

- **The front end does not require the session's target.** Upstream's unit says `Requisite=graphical-session.target`; `rouge/xdg-desktop-portal.bst` takes that one line out and fails if it is not there exactly once. With it, a question asked while the target was down failed the unit's job, the bus did not hear of it, and it held the name for 120 s, with every app that asked in that time, also when the session was up again (measured). `PartOf=` and `After=` stay. Only the target's own drop-in still has a `Requisite=`. Do not put one in a unit that the bus starts.
- **It picks its backends once, at its start, by `XDG_CURRENT_DESKTOP`.** Started before the session has told the manager that name, it would offer no `Settings` for as long as it lives, so the name stands in its own unit too (`50-rouge-portal-front.conf`). The tests compare the two (`G3`) and the portals that an early front end offers with those of one started in the session (`F15`).
- **A backend started early lives on into the session** with the environment from before it: no `WAYLAND_DISPLAY`. Whoever starts a dialog takes the display from the session (the person's service manager), not from the backend's own environment.
- **A front end started while `rouge-portal` is masked has no `Settings`** until it is started again. An app that asks is told so at once.
- **A backend that hangs, and has not ended, holds an app for 25 s**, D-Bus's own time for an answer; then the app gets an empty answer. One that ended is started again by the next question.

## How clients reach you

Speak Varlink on your Unix socket: one JSON object followed by a NUL byte each way (`{"method": "org.example.Thing.Do", "parameters": {...}}`, a reply `{"parameters": {...}}` or `{"error": "org.example.Thing.NotAllowed", "parameters": {...}}`). It is what systemd and our account service speak, `varlinkctl call` talks to it for debugging, it needs no message bus, and a client in any language is a socket and a JSON parser:

- Rust: `std::os::unix::net::UnixStream` and `serde_json`; `rouge_peer::write_message` and `read_message` do the framing with a bound and one deadline for the whole message (`os/services/example/src/bin/user.rs`). Parse a message straight into your own types (`#[derive(Deserialize)]`, `deny_unknown_fields`), never into a generic JSON value, and never put what a caller sent into your reply.
- TypeScript on Node, as a client: `net.createConnection(path)`, write `JSON.stringify(call) + "\0"`, and keep what arrives in a buffer until it holds a `"\0"` (a reply may come in several pieces).

A service written in Node cannot use `rouge-peer`, and Node's sockets give neither `SO_PEERCRED` nor a pidfd: it cannot tell who calls. Such a team either puts a small Rust front before it (the front checks the caller with `rouge-peer` and passes the request on, with the caller's class, over a socket only the service's user can open), or serves no caller check at all, and then only answers that anyone on the machine may have.

A Flatpak app sees no socket under `/run` by default (seen: the folder is not in its sandbox). An app given `--filesystem=host` (where it is `/run/host/root/run/...`) or your socket's folder reaches it, and `rouge-peer` names it a sandbox of that app (seen; part `SV9` of the test). Do not ask apps to be given it; an app talks to the system through portals.

How an app is given a socket's folder, since the Flatpak permission ceiling ([flatpak-ceiling.md](flatpak-ceiling.md), T277): not by a flag. A `--filesystem=` on `flatpak run`, a line in the app's own metadata or a person's `flatpak override` only asks; what an app gets is capped by the image's ceiling (`/usr/share/rouge/flatpak/ceiling`, the same for every app, with no line for any service's folder) and by that one app's grant file (`/var/lib/rouge/flatpak/grants/<app id>`, root's, a `filesystem /run/<your folder>` line). The app must ask for the folder and the grant must allow it; either alone gives nothing. Grant files are to be written by the system's service behind the first-launch dialog (D143, not built yet); until it exists only root writes them, as `SV9` does for its test app. Neither the app nor another program of the person can widen it.

D-Bus is in the image (the system bus is `dbus-daemon`) and is fine for a service that must fit an existing D-Bus interface. A service on the system bus needs a D-Bus policy, which a service may not install today: ask first (see "Where your files go"). Then ask the bus `GetConnectionCredentials` for the caller's `ProcessFD`, which is a pidfd, and refuse when there is none (our `dbus-daemon` gives one: seen on the lab PC with `main`'s development image, 2026-12-22); with it, the caller's control group can be read and confirmed as `rouge-peer` does for a socket, but `rouge-peer` has no call that takes a pidfd from the bus yet.

What the bus says about a Flatpak app (seen on `main`'s development image, aarch64, Flatpak 1.18.6, 2026-12-22, four starts of one app): the app does not connect to a bus itself. Flatpak's `xdg-dbus-proxy` does, one process for both buses of that start, so the `ProcessID` and the pidfd the bus gives are the proxy's, not the app's. The proxy runs inside the app's own `app-flatpak-<id>-<n>.scope`, so its control group names the app as the app's own processes' would. So: tell an app from the person by the control group, never by the process's name or number; and a caller in the person's slice that is in no scope of an app is not a Flatpak app started by our Flatpak, which starts none without its scope (T686, below), but is not proven to be the person's own program either (a `flatpak build`, or a Flatpak of the person's own, may run a sandbox with no scope), which is why a service that grants something to "the person, not an app" names that case in its review. An app reaches the system bus at all only through a `system-talk` line in its grant file ([flatpak-ceiling.md](flatpak-ceiling.md)); the ceiling drops the flag otherwise, without a message.

**Say a code, never a sentence.** What a person comes to see is a code with its values (`reason: wrong_password`, `code` and `names`), and the program that shows it has the words, in the person's language (D95). English is for the journal. `os/tools/interface-words`, one of the source checks, refuses a field of prose in a `*.varlink` file that has no `code: string` beside it; a name or somebody else's words go into its list of exceptions, each with its reason.

## Who is calling

The rule, before any code ([D183](../../decisions/D183-an-apps-name-only-restricts.md)): an app's name may only take rights away, never give them. A program that runs outside a sandbox is the person, whatever it calls itself, so give it what you give the person and no more. Give no app id anything you refuse the person; only the system's own programs are to run outside a sandbox ([D413](../../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md)). The rule that enforces it ([system-programs.md](system-programs.md)) only logs for now, and a program of the person gets past it by making a mount namespace of its own, so do not count on it.

Use the crate `rouge-peer` (`os/peer/`): in this repository by path, in yours by git at a pinned commit:

```toml
rouge-peer = { git = "https://github.com/rougeos/rouge", rev = "<commit>" }
```

Accept with `rouge_peer::serve(&listener, &slots, refusal, handler)` (`os/services/example/src/main.rs`). At its start it makes a fixed set of threads, as many as slots can be held at once (`slots.most()`: the total, and root's own per-user limit); with the accepting thread that is every thread your service has, whatever callers do, so `TasksMax=` is exactly one more (the skeleton: 4 + 32 + 1 = 37). On each connection, on the accepting thread:

1. The control-group half of `rouge_peer::caller`, before anything else. (The mount list is read later, in step 3.) On `Err`, the refusal is sent if the socket takes it at once, and the connection closed: a refused caller gets the whole refusal, part of it, or only the close, never a wait. Refusals are logged sparingly (the first, then one in a hundred, with the count), so that no caller can fill the log.
2. A `Slot` from your `Slots` (connections per user ID and in all; root's apart, and held to the per-user limit). It takes a `Caller`, so an unchecked connection cannot hold one. None: closed at once (logged sparingly too).
3. Only then the connection goes to a free thread, which reads the caller's second sign (its mounts, below; refused as in 1), runs your handler and gives the slot back when it returns (or panics). One user opening and closing connections as fast as four processes can (two million in 20 s, `SV12`) does not keep root out.

A client connects with a connect that waits (Rust's `UnixStream::connect`, Python's without a timeout set before it): one that does not wait is refused with EAGAIN whenever the socket's queue is full, which one user can make it (seen in `SV12`). The deadlines of `read_message` and `write_message` bound what a handler waits for; the check and the slot, on the accepting thread, ask nothing of the caller and are not under them. There is no orderly stop: on SIGTERM the process ends where it is; a service that must finish something first writes that itself. Log sparingly whatever a caller can make you log for free (the skeleton's "no message" line: one in a thousand), or a flood pushes your other lines out of the journal (seen). Write each line with `rouge_peer::log!`: `eprintln!` panics when whoever read your log has gone, and a program built to stop at a panic ends there, in the middle of its work (seen, T1888).

In your handler: one message with `read_message(stream, max, time)`, bounded in size and in time for the whole message; one reply with `write_message`, also with one deadline. `serve` returns only when accepting fails in a way waiting does not mend; exit then, and systemd restarts you. Running out of descriptors is waited out. `read_message` drops bytes that come after the first NUL: it serves one call per connection, and a connection that carries several (Varlink's `more`, or a client that sends its next call before the reply) needs a reader that keeps them, which the crate does not have.

A message that holds a secret, such as a password, is read with `read_secret` instead: into memory that is locked, in no core dump and wiped when you drop it, and the crate makes no other copy. Where that memory cannot be locked it reads nothing and says `NoMemory`: tell the caller. Parse it into types that borrow (`&str`), or the parser makes the copy.

The crate answers the user ID the caller connected with, and where it runs: `Root`, `System { unit }` (a system unit not running as root), or `User { sandbox }` where `sandbox` is `None` or `Flatpak { app_id }`. It reads the peer's credentials from the socket, takes a pidfd for the peer from the kernel (no pidfd: refused), reads its control group and confirms it against the pidfd, then checks the pidfd again. A second sign must agree: inside a Flatpak sandbox `/.flatpak-info` is a mount, which an app can neither make nor remove, so the caller's mount list (`/proc/PID/mountinfo`) is read between two more looks at the pidfd. In an app's scope and in a sandbox is that app; in neither is the person; one without the other is refused (`SV3`). The list takes about half a millisecond, so `serve` reads it on the thread that has the caller's slot. The file itself is not read: `/proc/PID/root` is closed to a service with a user of its own and to a hardened user unit (measured, T807). One exception, for a process that another part of the system names by number (`rouge_peer::process`, the account service's answer to polkit): what polkit names for a sandboxed app is its bus proxy, which is in the app's scope and has the file in its root and not as a mount. There, and only in an app's scope, the file is read and has to name the same app; it is taken only from a root in memory (tmpfs) and only as a plain file with nothing mounted over it; the reader is root with `CAP_SYS_PTRACE`. Any step that cannot tell refuses: a lookup that fails never makes up an identity (no stand-in user, no process number in the answer). A process that really runs as the user nobody (65534) is answered as what it is: a system caller.

Three more questions about a caller have their one answer in the crate. Whether it has closed the connection: `has_left`, or `has_left_within` to wait for that. Whether it may call, where something is meant for root, the person at the screen and the setup of a new computer: `Who::of` and `may_call`. Whether a user ID is a person's: `PEOPLE`. A state file that others read is replaced with `state::publish`.

**What only an administrator may** is decided by `caller.is_administrator()`, asked for each such thing, also on one connection. It says whether that person is an administrator at this moment, by the computer's user database. Never go by the groups of the caller's process (`SO_PEERGROUPS`): they are those of its sign-in, and a right that was taken since is still in them. It is no for root and for system units, which you name yourself, for an app in a sandbox, and wherever the answer is not known: no such account, no account service, no answer in 2 s. It works for a service that is not root, inside the skeleton's restrictions, and needs one more thread for each person who asks at that moment, 16 at most (`TasksMax=`); a 17th question is no at once.

What it **cannot** tell, and what you must therefore never build on:

- **One of a person's unsandboxed programs from another.** Any of them can move itself into any control group of the person's own service manager, `session.slice` or a scope named after any app (measured: the move succeeds), and they can read each other's memory. The desktop, a terminal, an agent and an app run outside a sandbox are all the person. So **a sandbox is a restriction, never a grant**: refuse a Flatpak app what the person's own programs may do if you must, but never give an app id something you refuse the person; any unsandboxed program can make a scope with that name. The crate has no call that would let you.
- **An app's id is known only from its scope's name.** Flatpak puts an app in its scope through the person's service manager. Upstream's starts the app all the same when that fails, in the control group of whoever started it. **Ours does not start it** (`os/patches/flatpak/0004-no-start-without-a-scope.patch`, T686): after the manager's job it reads its own control group and must be in the scope it asked for, or it ends with "... is not started, because it got no scope of its own" and the reason. That holds for apps, for a runtime started by itself, for the Flatpak portal's sub-sandboxes and for a launch through Flatpak's library (test `F11`).

  A sandbox without a scope can still be `flatpak build`, or a Flatpak the person brought or built themselves. The second sign refuses both: the mount says sandbox, and the control group does not. One case has neither sign, the extra-data script an app's install runs; it sees neither the network, a bus nor `/run`. So a sandbox may still only take rights away. A Flatpak id holding a `-` is written `\x2d` in the scope's name; the crate decodes it.
- **A person's rootless container** into which your socket is shared runs as the person (its user namespace maps the person to themselves) and is the person, unsandboxed; a process of a subordinate ID is refused (it has no slice of its own). Do not share your socket into containers you would not trust as the person (containers are T215's).
- **A process started as another user from root's session** (`runuser -u alice` in root's login) is refused: it runs as alice in root's slice, and nothing says it is alice's own. Root acts as root instead.
- Where the caller was when it connected (it is judged where it is at the check); a connection handed to another process; anything about root.

Test 8 of the crate's table below is that case; `SV4` in the skeleton's test shows it on a running image.

**The user ID alone.** `rouge_peer::peer_uid` reads the number the socket has and judges nothing. It is not a caller check: what it gives is an `UncheckedUid`, which does not pass where a checked caller's user ID is asked, and a socket with no peer recorded gives none. Two places of the account service use it on purpose, neither of which the whole check can replace without changing who is let in (T309):

- **The user database** (`/run/systemd/userdb/com.rougeos.Accounts`) answers every user, and its records hold nothing secret. Whatever looks up a user asks there: `nobody`, a container's processes under a subordinate ID, and processes early in the start in a control group no rule knows, all of which the check refuses (a person's own rootless container that runs as the person, it takes). The number only counts connections, per user.
- **`room`, on root's socket**, which only root can open. It asks for user ID 0 once more, so that a changed mode cannot open it to others. It does not ask where that root process runs: root can claim anything, and the check would refuse root in a group it does not know.

Anything that answers by who calls uses `caller` or `serve`.

One exception. The installer's service on the stick (`rouge-installer`, task T1561) is Python, like the engine it drives, and checks only the caller's user ID (`SO_PEERCRED`) against its screens' user. That is accepted there because the stick runs no sandboxed app and no other person's program; a service on an installed system uses `rouge-peer`.

### An app of ours, by its id

Some ids are kept for the apps this image carries itself: `com.rougeos` and every name under it, listed in `/usr/share/rouge/flatpak/reserved-ids` ([apps.md](apps.md), "The ids kept for the image's own apps"; T527).

**What the compositor (T609) and our services may rely on:** when our Flatpak names an app, by its scope or as `org.flatpak` on the Wayland connection, and the id is on the list, then the app, its platform and its extensions were this image's files when it started.

- It does **not** say that the app still behaves. It may have read something hostile.
- It does **not** hold against the person's own programs outside a sandbox, which can claim any id (D183). Never give an id what the person is refused.
- An id that is not on the list proves nothing. If the list cannot be read, nobody is ours.
- The compositor must always offer the security protocol: without it, Flatpak uses the plain connection (read, `flatpak-run-wayland.c`).
- The scope is `app-flatpak-<id>-<number>.scope`. Take the number off at the last `-` first, then undo systemd's escaping (`\x2d` is a `-` of the id): the other way round, `com.rougeos-x.App` could be read as `com.rougeos`.

A program that reads the list itself reads it as Flatpak does (`reserved_ids_match` in `os/patches/flatpak/0007-ids-kept-for-the-image.patch`): the header line, one name a line, a name stands for itself and for what follows it after a dot, ids are compared byte by byte (capitals count), and any fault means that the list cannot be read.

## State and secrets

On Rouge, `/var` and `/etc` are in memory and are new at every start. The machine area, `/var/lib/rouge/area`, is the persistent place for the machine: an encrypted image opened with a key only this machine's TPM computes (spec 04 sections 1.3 and 3.6).

| Kind | The one place | Made by | After an update | After a reset or a new TPM |
| --- | --- | --- | --- | --- |
| The machine's state | `/var/lib/rouge/area/services/<service>/` (`StateDirectory=rouge/area/services/<service>`) | systemd, with your user as owner, 0700 | kept | gone |
| A secret your service makes | a 0600 file in that folder, made at its first start (`rouge_peer::state::secret`) | your service | kept | gone |
| A person's state | `~/config/xdg/state/<service>/` (`StateDirectory=` of the user unit) | the person's manager | kept | goes with the account |
| A person's secret | a 0600 file in that folder | your per-user service | kept | goes with the account |

**Your folder has a size limit, and you declare it** (task T916). The area is shared and small: of its 128 MiB about 32 MiB can hold files. Each folder is held by a limit of the file system's own, so that no service takes the room of another or of the accounts:

| Folder | Limit | |
| --- | --- | --- |
| `shared/` | 4 MiB | `shared/bluetooth/` takes at most 2 MiB of it, `shared/networkmanager/` 1 MiB, `shared/networkmanager-state/` 256 KiB |
| `services/` | what is declared inside it, and 1 MiB | every service's folder together; computed at each start (T2653) |
| `services/<service>/` | what you declare, at most 4 MiB | ask for what you need: the example takes 1 MiB |
| `crash/` | 6 MiB | |
| everything else, the accounts first | none | at least 8 MiB stay theirs; the source checks fail when the limits above would leave less (`os/tests/test_area_limits.py`) |

Declare it in a file your element installs, `/usr/lib/rouge/area.d/<service>.conf`, one line, and list that path in your `allowed-paths`:

```
services/rouge-example 1M
```

The build refuses a service that has a `StateDirectory=` in the area and no such line (`os/tools/service-check`). A folder with no line is counted in `services/`. The machine area's script reads these files at every start, before your service runs; a changed number is applied at the next start. A limit counts everything under your folder.

**At your limit** a write, a new file and a rename fail with "Disk quota exceeded" (`EDQUOT`), an atomic replace too, since the old and the new file are both there for a moment: leave room for twice your largest file. Removing works, and writing works again after it. `rouge_peer::state::save` answers `NotSaved`, and what was there stays. Very small files (2 KiB or less) are stored with btrfs's own tables and count in blocks of 4 KiB and more, not by their length.

The machine area is encrypted at rest with the TPM already, so a secret in your own 0700 folder is as protected on disk as a TPM-sealed credential. `LoadCredentialEncrypted=` of a file made with `systemd-creds encrypt --with-key=tpm2` and kept in the area also works (measured across a reboot), if you prefer that the secret never sits in your folder; do not use systemd's host key, which lives in `/var` and is lost at each start.

**Product images import no credentials from outside the signed image** (task T218: `systemd.import_credentials=no` on the signed kernel command line). A secret or a setting cannot be given to your service by a file on the boot partition, by the firmware, or by the hypervisor. A secret from outside comes in through your service's own interface, from a person or an administrator.

Use `rouge_peer::state` for these files; each helper is there because a first version of the skeleton got it wrong:

- `state_dir()`: your one `StateDirectory=`; refused if unset, empty, relative or a list.
- `secret(dir, name, len)`: read if it is there; made if not, in a temporary file that is written and synced first, then linked to its name, which never replaces one that is there. So the name only ever holds a whole secret (a crash in the middle used to leave an empty one, and the service then refused to start for ever), and two starts at once end with the same secret. A secret of the wrong length is refused, not replaced.
- `save(dir, name, data, max)`: a temporary file of a name no other writer uses, synced, renamed over the old, the folder synced. `NotSaved` (the old file is still there: keep what you had in memory) or `Unsure` (the new file may be there: exit, and let systemd start you again from what the disk holds; the skeleton does). Data longer than `max` is refused before anything is written.
- `load(dir, name, max)`: with the same `max`, so that what was written can be read. Then parse strictly, and stop if you cannot: never start again from zero, never drop what you do not understand (the skeleton's counts are `[[uid, count], ...]`, user IDs in order, each once).

Change memory only after a save: the skeleton builds the new counters apart, saves them, then takes them (a user who had no counter still has none after a failed save).

Add your service's row to [What the computer's services keep](what-services-keep.md): what it keeps, how large at most, who may change it and whether it goes into a backup. The computer's services keep small files, and no database ([D281](../../decisions/D281-the-computers-services-keep-small-files.md)).

Never write: anything under `/usr`; `/etc`; `/var` outside the machine area; the boot partition; the root of a person's folder; a file outside your `StateDirectory=`.

## The test you bring

A part of the accounts test (`os/tests/accounts.py`, as part `SV` runs `os/tests/service-guest.py`), with two people signed in. After a build `SV` runs in the job `short-3` of `accounts.yml`, and in a full run by hand in the job `O`; how to register a part is in [os/README.md](../README.md), "Where a new thing goes". Each result passes only when every one of its checks ran and held (a check not reached, a command that failed, or an exception fails it), and a result whose control failed fails too; the host takes exactly the results it expects, each a boolean. At least:

1. It starts hardened: its user and number, no capability, `NoNewPrivs`, a syscall filter, `systemd-analyze security` at most 1.0 (above that, a reason in your README).
2. It answers the callers it should, each reply whole and exact, and
3. refuses the ones it should, **with the first as the positive control in the same run**: a refusal that would also happen to a caller who should be served proves nothing. Prove the class from your own log line, not from a shared error.
4. A forged control group gains nothing: a person's process that moves itself into `session.slice` or into a scope named after an app, the move seen to succeed, is treated as the person.
5. Its state survives a restart, a kill (each a new main PID) and a start of the machine; its secret is unchanged (its hash carried across the start by the host).
6. Stopped, it leaves no process and nothing in `/run` but its socket (each checked on its own).
7. A real sandbox, if apps may reach you: what it sees, and a real call from inside it refused as that app (`SV9`).
8. A per-user half: nothing written when the person's folder is not mounted, the folder seen whole before and after (`SV10`).
9. No machine area, no service, and nothing written on `/var`: each case's socket, start job, process and folder proven (`SV11`).
10. One user's flood of connections does not keep root out, and the service's tasks stay at its fixed number (`SV12`).
11. A start that fails costs next to nothing and the service comes back by itself: made to fail by a drop-in, called without pause for a minute, then mended and called once, the socket never touched (`SV17`); the same for an assert and a required unit that fails (`SV18`).

Every command's status is read before its output, and a check that cannot run fails.

The skeleton's part takes about three minutes, two starts of the machine included; yours should stay under five.

## Review

Your service is **privileged** if it runs as root or with any capability, or if a process of another person, or a sandboxed app, can reach it. A privileged service is merged only after two outside readings, one for correctness and one for security (AGENTS.md, "Outside reviews"), with its sources in the prompt. Each finding gets a test written first and seen to fail, then the fix. The crate's own tests are written that way: each fault the reviews of two earlier services found, put back as it was, makes its test fail.

| What the reviews found | The rule |
| --- | --- |
| 1. A process number reused before it is named | The peer is the pidfd the kernel gave; anything read by number is confirmed by it afterwards |
| 2. A check that fell back to the process number | No pidfd, no answer |
| 3. A file planted by the caller opened, as root, before the caller was checked | Nothing the caller controls is opened before the check, and never as root; a file of the caller's comes as a descriptor it passed |
| 4. Unbounded reads | Every read bounded in size and time, for the whole message |
| 5. A failed lookup reported as "nothing" | Cannot tell means refuse |
| 6. A slot held before the peer was checked | The check first; a slot needs a checked caller |
| 7. A suffix match where an exact app id was meant | Ids compared whole |
| 8. The desktop and "system apps" named by their control group | Unsandboxed programs of a person are the person; a sandbox only restricts |
| 9. A thread made for each connection before the check (T213): fifty connections of one user used every task the unit allowed, and root was locked out | `rouge_peer::serve`: check and slot on the accepting thread, a thread only for a slot |
| 10. A write timeout per write (T213): a reader taking a little at a time held a reply for ever | One deadline for the whole message, both ways |
| 11. A caller's JSON sent back as the reply (T213): `{"error": ...}` was echoed | Messages parsed into types; replies built from the service's own values |
| 12. A secret's name taken before its bytes were written (T213): a crash left an empty secret, and the service never started again | `rouge_peer::state`: written, synced, then linked |
| 13. The state folder made on `/var` in memory when the machine area was not mounted (T213) | `AssertPathIsMountPoint=` |

Your README holds a threat list, filled in: who can reach each socket; what your service can do that its caller cannot; what it reads that the caller controls; what it does when it cannot tell.

## Licences

Your element installs the licence text of every crate in your binaries under `/usr/share/licenses/<service>/`: yours, and each vendored crate's from `.cargo-home/vendor/*/`. The skeleton's element does it in a loop: a file named `LICENSE*`, `LICENCE*` or `COPYING*`, in any case, is a licence text; a `NOTICE*` is installed beside it but is not one; a crate with no licence text fails the build. Your code's own licence must allow us to ship it in a public image.

`os/tools/own-elements check` holds every element of ours to this, not only a service's: an element that installs something brings license texts, or says in one comment line why it brings none (`# License texts: none. WHY`), or another element brings them (`# License texts for: NAME`, as `rouge/kernel-licenses.bst` does for the kernel). One with crates of its own puts theirs under `crates/`. It reads the files only.

## What the build checks

- `os/tools/service-check sources`, in the job `lint (sources)` at the start of every run of `base.yml`, so that a fault is known in the first minutes and not after the image build (T1347). It reads what the repository itself holds: your `units/` and `sysusers.conf` under `os/services/<service>/` (and any other file your `allowed-paths` names that is there), laid out as `allowed-paths` says and given to the same `paths` check as below; then the registry, and of `os/files` the sysusers files and the names of the `rouge-*` units. So every file of `units/` needs its line in `allowed-paths`, and `X.conf` beside them is taken for `X.d/rouge-<service>.conf`. What your element takes from a pinned commit is not judged by `paths` here, and nor is what is built or linked by its commands. It also reads every `rouge-*` unit file under `os/`, `desktop/` and `hardware/` (folders named `tests` aside), a variant's among them, by the same two rules that the image's lint has for them: the name is registered or reserved, and each `.service` refuses `@aio` or the three, with the lines about the run folder, the kernel's settings and the console. The names of `rouge-*` drop-in folders, and those that an element's commands put under a unit folder, are judged too. Both lists, `allowed-paths` and the checker's bound, are also checked early against the paths that your elements' `install` and `ln -s` lines name (a line with a loop or a glob is only counted), and an allowed path that no line installs is noted. It cannot judge a unit that an element writes or changes while it builds, or that a program writes. It adds no rule to those of the image's lint and lifts none: the checks below, on what was really installed, are the ones that count.
- `os/tools/service-check paths rouge-<name> <dir> <element>`, in the image job on each element found under your folder (an element directly in `os/elements/services/`, or a link, fails the job): the checkout exists and is not empty; every entry is a file, folder or link, with no set-uid, set-gid or capability, never writable by everyone, inside the bound and your `allowed-paths`; a folder only on the way to such a file; every link stays inside what you may install, a `.wants/` folder holds only links, and nothing under `usr/lib/debug` is a link; your units follow the lines above; a `StateDirectory=` in the machine area is `rouge/area/services/<service>`, and `usr/lib/rouge/area.d/<service>.conf` declares its limit, at most 4 MiB; a socket listens only under `/run/<service>/`, and in a user unit only under `%t/<service>/`, with `SocketMode=0600` and `DirectoryMode=0700`; each `.service` refuses `@aio`, or io_uring's three calls by name, and one with `ProtectKernelTunables=yes` has `PrivateNetwork=yes` or `BindReadOnlyPaths=/sys`; a service that runs only as the person installs no system unit and no sysusers file, and only a service that runs as the person may install a compositor shell piece (`usr/share/rouge/shell.d/<service>.shell`, a regular file with only `command` under `/usr/libexec/<service>/` installed in the checkout and optional `order` 0 to 999); the two portal backends alone, `rouge-portal` and `rouge-secrets`, may each install a bus file and a `.portal` file, and `rouge-portal` the front end's settings file and the bus file of a second name that no `.portal` file lists (`rouge-notices`, T1832), by their whole paths, and what they say is read (T341, T1536); no `.portal` file lists `Notification` yet; your sysusers file holds only your own `u`/`g` lines with your registered number and no home or shell; the registry's element for you exists in your folder and is not a link. A checkout without extended attributes fails (`--no-xattr` for a local run elsewhere).
- `os/tools/service-check users /`, in the lint job inside every image: no `.portal` file but those two backends', no settings of the portal's front end but ours, and no `/etc/xdg-desktop-portal`; the registry has each `rouge-<name>` and number once, in the range, or the word `person` for a service that runs only as the person and has no user, with an existing element in its folder, and no name the base uses; every `rouge-*.conf` sysusers file follows the rules above; no other file takes a number or range of the range or puts anyone in a service's group or a service's user in a group; no sysusers.d file under `/etc` or `/usr/local`; in `/etc/passwd` and `/etc/group` each name once, only registered names in the range, each with its number, no home or shell, in no member list; every `rouge-*` unit of the image belongs to a registered or reserved name, and each `.service` among them refuses `@aio` or the three (the desktop's own units are named in the checker as not held to it), and has the line that goes with `ProtectKernelTunables=yes`.
- `os/tools/service-check-test`, first in the lint job, as a user and as root: the checker against a planted fault for each of its rules (deleting any rule fails it, but the guard for a file that vanishes mid-walk).
- On the running image, test G22 (`os/tests/unit-locks-guest.py`, in the integrity group `play`): our services (`rouge-*`), NetworkManager and wpa_supplicant run with the locks that their unit files ask for. It compares them with what each main process has. Any difference fails, but for the units in `os/tools/run-not-yet`, and a line there that is no longer needed fails too. Its output names units and locks only; `--detail` prints what was found.
- The skeleton's element is in `os/files/product-absent`, the one list of elements no product image may carry, checked before the image job builds (`os/tools/product-absent`). Put yours there too until your service is taken into the product.

## Not yet

- A grant to a named app: it needs apps started by a launcher the OS controls (portals); not in this brick.
- A contract for changing a state file's format: the skeleton's strict loading stops the service on a format it does not know, which is the safe default, not a migration.
- Retries: `Count()` changes state, so a client whose connection breaks after it sent the call cannot know whether it counted; the skeleton's client does not retry. A service whose calls change state says in its interface which calls are safe to repeat.
- A machine without a TPM has no machine area, so no persistent state for services; a person's state is not affected.
