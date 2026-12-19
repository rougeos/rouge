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

Name your service `<name>` or `rouge-<name>` (the skeleton is `rouge-example`, its folder `example`). Install only:

- programs under `/usr/libexec/<service>/`;
- units named after it in `/usr/lib/systemd/system/` and `/usr/lib/systemd/user/`, and their links in `sockets.target.wants/`, `timers.target.wants/` or a user target's `.wants/`;
- `/usr/lib/sysusers.d/<service>.conf`, `/usr/lib/tmpfiles.d/<service>.conf`;
- data under `/usr/share/<service>/`, licences under `/usr/share/licenses/<service>/`;
- a D-Bus policy `/usr/share/dbus-1/system.d/<service>.conf` if you must speak D-Bus (see "How clients reach you").

`os/tools/service-check` holds that bound; your `allowed-paths` narrows it to what you use. Nothing goes in `/etc`: on Rouge `/etc` is an overlay in memory over the image's own, rebuilt at every start.

## The system unit

Start from `os/services/example/units/rouge-example.service` and its socket. It scores 0.7 ("SAFE") in `systemd-analyze security` on our image; the account service, which must act on the host's mounts and devices as root, scores 7.6. Take a line away only when your service cannot work with it, and say why in a comment beside it. Each line:

| Line | What it stops | What breaks, if you need it |
| --- | --- | --- |
| `User=`, `Group=` (your sysusers user) | Everything root could do | Nothing a service of this kind needs |
| `CapabilityBoundingSet=` (empty), `AmbientCapabilities=` (empty) | Any capability, even through a set-uid program | A service that must mount, change owners, signal others' processes. If you need one, you are a privileged service (see "Review") |
| `NoNewPrivileges=yes` | Gaining rights through set-uid files or file capabilities | Running set-uid helpers (you should not) |
| `ProtectSystem=strict` | Writing anywhere but your state, runtime and cache folders | Writing elsewhere: declare `ReadWritePaths=` and say why |
| `ProtectHome=yes` | Reading people's folders | A system service that reads a user's files: it should not; have a per-user service do it |
| `PrivateTmp=yes` | Sharing `/tmp` with others (planted files, races) | Nothing |
| `PrivateDevices=yes`, `DevicePolicy=closed` | Device nodes | Hardware access: name each device with `DeviceAllow=` and drop `PrivateDevices` |
| `PrivateNetwork=yes`, `IPAddressDeny=any`, `RestrictAddressFamilies=AF_UNIX` | The network | A service that talks to the network or to devices over it: drop the first two, add `AF_INET AF_INET6` (and `AF_NETLINK` for addresses and routes), and say what it reaches |
| `PrivateIPC=yes`, `RemoveIPC=yes`, `KeyringMode=private` | System V IPC and others' kernel keyrings | Nothing |
| `ProtectKernelTunables`, `ProtectKernelModules`, `ProtectKernelLogs`, `ProtectControlGroups`, `ProtectClock`, `ProtectHostname` | Changing the kernel's settings, modules, logs, control groups, clock, host name | Nothing a service of this kind needs |
| `ProcSubset=pid` | `/proc`'s system files | Nothing |
| **Not** `ProtectProc=invisible` | It would hide other users' processes in `/proc` | With it, the caller check cannot read the caller's control group (measured: ENOENT), so every caller of another user is refused |
| `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `LockPersonality=yes` | Making namespaces, real-time scheduling, other execution personalities | Running containers or real-time audio: say so |
| `MemoryDenyWriteExecute=yes` | Memory that is both written and run | **Any JIT: Node, a JavaScript engine, LuaJIT, the JVM.** A service in Node must drop this line; it is then worth a sentence in your threat list |
| `SystemCallArchitectures=native`, `SystemCallFilter=@system-service`, `SystemCallFilter=~@privileged @resources`, `SystemCallErrorNumber=EPERM` | System calls a service has no use for | A call outside the set fails with EPERM: read your journal, then add that call by name |
| `UMask=0077` | Files that others can read | Nothing |
| `LimitCORE=0` | Core dumps of a process that holds secrets | Debugging by core dump |
| `MemoryMax=`, `TasksMax=` | A runaway or a flood taking the machine | Set your real numbers and say how you chose them |
| `StateDirectory=rouge/area/services/<service>`, `StateDirectoryMode=0700` | (Where your state lives; next section) | |
| `Requires=`/`After=rouge-machine-area.service` | Starting before your state can be read | A machine with no TPM has no machine area: your service does not start there |

Two traps measured on our image:

- **`DynamicUser=yes` and `RestrictSUIDSGID=yes` break `openat2`**: systemd implements both with a seccomp filter that cannot see `openat2`'s flags, so every `openat2` fails with ENOSYS (measured). `openat2` with `RESOLVE_BENEATH` is how you open a path inside a folder safely, so these two lines are out; `NoNewPrivileges=yes` and `UMask=0077` stand in for most of what they give. A dynamic user would also change at each start.
- **Your socket's folder must not be your `RuntimeDirectory=`.** systemd deletes the runtime folder when the service stops, and the socket with it; the socket unit then still says "active" but nobody can connect (measured). The skeleton's socket is in `/run/rouge-example/`, its runtime folder (if it had one) would be `/run/rouge-example-run/`.

**Socket activation.** Give your service a `.socket` unit and link it into `sockets.target.wants`. The socket exists from the start, its mode is in a file a reviewer reads, and the service starts at the first connection. Use one socket per kind of caller you serve (a root-only one at mode 0600, an open one at 0666), never one socket whose code decides from the mode.

**Who it runs as.** A fixed system user, in `/usr/lib/sysusers.d/<service>.conf` **with its number**: `u rouge-example 850 "Rouge example service" / -`. Ask the OS coordinator for a number in `os/files/services/users` (range 850 to 899). System users are made when the image is built, and sysusers gives out numbers in the order of its files: a number left to it can move at an update, and every file you own would then belong to someone else. Your service owns no file outside its `StateDirectory=` (systemd keeps that folder's owner right; nothing keeps any other's). Root, or a user with `AmbientCapabilities=`, only if the service must act as root: that makes it privileged.

## The per-user unit

Start from `os/services/example/units/rouge-example-user.service`. It is a user unit, run by the person's service manager as the person. The same lines apply but `User=` (it is the person), the capability lines (a person has none) and the kernel lines a user manager cannot set; the user manager runs it in a user namespace of its own so `ProtectSystem=strict`, `ProtectHome=read-only`, `PrivateTmp` and `PrivateDevices` work (measured). Put it in `app.slice` (the default); `session.slice` is the desktop's own (spec 32). Start it with `WantedBy=default.target` (or after `graphical-session.target`, spec 34) and a link in your element.

`StateDirectory=<service>` in a user unit is `~/config/xdg/state/<service>`, inside the person's encrypted folder; `ConfigurationDirectory=` is `~/config/xdg/config/<service>`, `CacheDirectory=` `~/config/cache/<service>`. (Before T213 these failed with exit status 238: the user manager put them under `~/.local`, which a person's folder does not have. The image now gives the user manager the session's variables.) Never write at the root of a person's folder: it holds `apps`, `config` and `user` only (D25).

## How clients reach you

Speak Varlink on your Unix socket: one JSON object followed by a NUL byte each way (`{"method": "org.example.Thing.Do", "parameters": {...}}`, a reply `{"parameters": {...}}` or `{"error": "org.example.Thing.NotAllowed", "parameters": {...}}`). It is what systemd and our account service speak, `varlinkctl call` talks to it for debugging, it needs no message bus, and a client in any language is a socket and a JSON parser:

- Rust: `std::os::unix::net::UnixStream` and `serde_json`; `rouge_peer::write_message` and `read_message` do the framing with a bound and a deadline (`os/services/example/src/bin/user.rs`).
- TypeScript on Node: `net.createConnection(path)`, write `JSON.stringify(call) + "\0"`, split what comes back on `"\0"`.

A Flatpak app reaches no socket under `/run` unless its permissions name it: do not ask for that; an app talks to the system through portals.

D-Bus is in the image (the system bus is `dbus-daemon`) and is fine for a service that must fit an existing D-Bus interface; then the caller is known by asking the bus for its process, which is a process number, not a pidfd: ask `GetConnectionCredentials` for its `ProcessFD` and refuse when there is none (whether our `dbus-daemon` gives one has not been checked; `rouge-peer` does not cover D-Bus).

## Who is calling

Use the crate `rouge-peer` (`os/peer/`): in this repository by path, in yours by git at a pinned commit:

```toml
rouge-peer = { git = "https://github.com/rougeos/rouge", rev = "<commit>" }
```

On each connection, in this order (`os/services/example/src/main.rs`, `serve`):

1. `rouge_peer::caller(stream.as_fd())`, before anything else. On `Err`, write at most a short `NotAllowed` and close.
2. A `Slot` from your `Slots` (connections per user ID and in all; root's apart). It takes a `Caller`, so an unchecked connection cannot hold one.
3. One message with `read_message(stream, max, time)`: bounded in size and in time for the whole message.

The crate answers the user ID the caller connected with, and where it runs: `Root`, `System { unit }` (a system unit not running as root), or `User { sandbox }` where `sandbox` is `None` or `Flatpak { app_id }`. It reads the peer's credentials from the socket, takes a pidfd for the peer from the kernel (no pidfd: refused), reads its control group and confirms it against the pidfd, then checks the pidfd again. Any step that cannot tell refuses: there is no "nobody", and no process number in the answer.

What it **cannot** tell, and what you must therefore never build on:

- **One of a person's unsandboxed programs from another.** Any of them can move itself into any control group of the person's own service manager, `session.slice` or a scope named after any app (measured: the move succeeds), and they can read each other's memory. The desktop, a terminal, an agent and an app run outside a sandbox are all the person. So **a sandbox is a restriction, never a grant**: refuse a Flatpak app what the person's own programs may do if you must, but never give an app id something you refuse the person; any unsandboxed program can make a scope with that name. The crate has no call that would let you.
- Where the caller was when it connected (it is judged where it is at the check); a connection handed to another process; anything about root.

Test 8 of the crate's table below is that case; `SV4` in the skeleton's test shows it on a running image.

## State and secrets

On Rouge, `/var` and `/etc` are in memory and are new at every start. The machine area, `/var/lib/rouge/area`, is the persistent place for the machine: an encrypted image opened with a key only this machine's TPM computes (spec 04 sections 1.3 and 3.6).

| Kind | The one place | Made by | After an update | After a reset or a new TPM |
| --- | --- | --- | --- | --- |
| The machine's state | `/var/lib/rouge/area/services/<service>/` (`StateDirectory=rouge/area/services/<service>`) | systemd, with your user as owner, 0700 | kept | gone |
| A secret your service makes | a 0600 file in that folder, made at its first start (`create_new`, then `fsync`) | your service | kept | gone |
| A person's state | `~/config/xdg/state/<service>/` (`StateDirectory=` of the user unit) | the person's manager | kept | goes with the account |
| A person's secret | a 0600 file in that folder | your per-user service | kept | goes with the account |

The machine area is encrypted at rest with the TPM already, so a secret in your own 0700 folder is as protected on disk as a TPM-sealed credential. `LoadCredentialEncrypted=` of a file made with `systemd-creds encrypt --with-key=tpm2` and kept in the area also works (measured across a reboot), if you prefer that the secret never sits in your folder; do not use systemd's host key, which lives in `/var` and is lost at each start.

**Product images import no credentials from outside the signed image** (task T218: `systemd.import_credentials=no` on the signed kernel command line). A secret or a setting cannot be given to your service by a file on the boot partition, by the firmware, or by the hypervisor. A secret from outside comes in through your service's own interface, from a person or an administrator.

Never write: anything under `/usr`; `/etc`; `/var` outside the machine area; the boot partition; the root of a person's folder; a file outside your `StateDirectory=`.

## The test you bring

A part of the accounts workflow's O job (`os/tests/accounts.py`, as part `SV` runs `os/tests/service-guest.py`), with two users signed in. At least:

1. It starts hardened: its user and number, no capability, `NoNewPrivs`, a syscall filter, `systemd-analyze security` at most 1.0 (above that, a reason in your README).
2. It answers the callers it should, and
3. refuses the ones it should, **with the first as the positive control in the same run**: a refusal that would also happen to a caller who should be served proves nothing.
4. A forged control group gains nothing: a person's process that moves itself into `session.slice` or into a scope named after an app, the move seen to succeed, is treated as the person.
5. Its state survives a restart, a kill and a start of the machine; its secret is unchanged.
6. Stopped, it leaves no process and nothing in `/run` but its socket.

The skeleton's part takes about two minutes, two starts of the machine included; yours should stay under five.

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

Your README holds a threat list, filled in: who can reach each socket; what your service can do that its caller cannot; what it reads that the caller controls; what it does when it cannot tell.

## Licences

Your element installs the licence text of every crate in your binaries under `/usr/share/licenses/<service>/`: yours, and each vendored crate's from `.cargo-home/vendor/*/` (the skeleton's element does it in a loop that fails on a crate with none). Your code's own licence must allow us to ship it in a public image.

## What the build checks

- `os/tools/service-check paths <service> <dir>`, in the image job on each of your elements: every file inside the bound and your `allowed-paths`; your sysusers file names only your registered user with its number.
- `os/tools/service-check users /`, in the lint job inside every image: the registry has each name and number once, in the range; every `rouge-*.conf` sysusers file matches it; no other file takes a number of the range; `/etc/passwd` agrees.
- The lint job checks that no product image carries the skeleton; it will check yours the same way until your service is taken into the product.

## Not yet

- A grant to a named app: it needs apps started by a launcher the OS controls (portals); not in this brick.
- The account service on `rouge-peer`: a later change, once the crate has passed both outside readings.
- A machine without a TPM has no machine area, so no persistent state for services; a person's state is not affected.
