---
id: T475
title: Containers for sandboxed apps: an engine of its own for each app, tried
status: in-progress
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T13:29Z
---

## Goal

The owner, 2026-12-22, answering T215: "There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"

Podman's API socket is the whole of a person's power, so a sandboxed app is never given it as it is. This task tries the way written in specs/37-containers.md (Q181): an instance of the engine per app, with its own store and socket, running inside the app's own view of the files.

It ends in an answer for the owner with what was run, not in a design alone.

## Done when

- [ ] A Podman service with its own store, started inside a mount namespace built like one app's sandbox, runs a container, builds an image and reaches the network, on main's image in a VM
- [ ] Shown by a test: a container started through that socket cannot mount a file the app itself cannot read, and cannot see another instance's containers
- [ ] What an editor's dev-container extension needs beyond the socket, tried with one real editor from Flathub under the permission ceiling
- [ ] Measured: time to start the instance, memory while idle, disk for a first image
- [ ] Whether one of the person's dev environments can be lent to an app the same way, said with what was tried
- [ ] The answer put to the owner with its limits (what more of the kernel such an app reaches), and Q181 updated

## Log

- 2026-12-22T12:50Z started
- 2026-12-22T12:52Z Started. Image: the TEST/dev image of main's green base run at the commit the rouge-dev Release names (same commit), in a QEMU VM on the Mac, 4 GB and 4 cores, made with os/tools/mac-vm in a folder of its own.
- 2026-12-22T13:03Z First result, on our image (Podman 6.2.1, kernel 7.4, aarch64 VM): an instance of its own for one app works.
  - Started as the person by a user unit: podman unshare (the person's 65,536 IDs, through newuidmap), then inside it a new mount and PID namespace built with util-linux, whose root is a fresh tmpfs with only the image's /usr and /etc, the app's data, the store and the grants; old root detached.
  - podman system service on a socket in the app's runtime folder. Its own store under ~/apps/<id>/containers, native overlay, cgroupfs manager, pasta network.
  - Pulled alpine, ran it, fetched a web page from inside it.
- 2026-12-22T13:04Z bwrap first: the view built by bwrap (0.13.1, inside podman unshare) runs containers, builds and reaches the network too, but bwrap always sets NO_NEW_PRIVS and every container inherits it.
  - Seen: sudo inside a container fails ("no new privileges flag is set"), NoNewPrivs 1. Setuid inside a dev container is ordinary (sudo, su, ping in some images), so bwrap as it is does not fit.
  - The same view built with util-linux unshare, mount and pivot_root: NoNewPrivs 0, sudo works.
  - A build with several users (alice and bob, files owned by each, bob refused alice's folder) passed through the socket in both forms.
- 2026-12-22T13:08Z Property (a), on our image: test t-view, 28 checks, all pass. Through app A's socket, each of these fails to mount or mounts with nothing of the person's in it:
  - /, the home, ~/user beyond the grant, ~/config, another app's data, our record of the app, the person's Podman store, config and socket, the session bus, /run/user/<uid> at large, another instance's socket, /proc/<outside pid>/root, /sysroot, a .. path, a symlink planted in the grant.
  - Also --mount bind and glob, an overlay volume, --rootfs, a local volume bound to a path, --log-opt path, kube play hostPath, build -v.
  - Devices: only what the view holds (null, zero, tty, fuse, tun...); --device of the disk, the card or the TPM is refused.
  - Fixed on the way: the view's PID 1 must reap (podman as PID 1 left zombies); the view now also has its own IPC namespace.
- 2026-12-22T13:08Z Property (b), on our image (t-flags): what each widening flag gives a container of app A.
  - --privileged, --cap-add=ALL: every capability, but inside the instance's user namespace only; mounts inside its own namespace; /sys/firmware unmasked; still nothing of the person's.
  - --pid=host: the instance's own PID namespace (the engine, conmon, pasta, the app's other containers), never the person's processes. With --privileged too, /proc/*/root reaches only the app's data and grant.
  - --network=host: the host's network namespace (13 abstract sockets, 8 listening TCP ports in the VM), as a Flatpak app with the network already has.
  - --ipc=host: the view's IPC namespace. --uts=host: the host name. --userns=host, --cgroupns=host, seccomp=unconfined, unmask, systempaths: nothing beyond the view.
  - Every container sees the machine's model (DMI) and the disks' names (/proc/partitions), as a Flatpak app does today.
- 2026-12-22T13:11Z Side fact, on our image: Flatpak's xdg-dbus-proxy runs inside the app's own app-flatpak-<id>-<n>.scope, and both buses give the proxy's PID as the ProcessID of the app's connection.
- 2026-12-22T13:16Z The editor, on our image: VS Code from Flathub (com.visualstudio.code 1.151.1, runtime Sdk 26.08), under the TEST ceiling, grant ~/user. Its instance runs beside it (store in ~/apps/<id>/containers, outside the app's view).
  - Flatpak shares $XDG_RUNTIME_DIR/app/<id>/ into the sandbox: the socket is there at the same path, nothing else to grant.
  - Inside the sandbox: docker 29.10.2 (a static client put in the app's data folder) with DOCKER_HOST at that socket: version (server Podman 6.2.1), ps, run with a pull, exec with a tty: all work.
  - The Dev Containers CLI (@devcontainers/cli 0.93.0, run by the editor's own Electron as Node): up, postCreateCommand, exec. /workspaces/proj is ~/user/proj, same path in the app and in the view.
  - Needed beyond the socket: a Docker client inside the sandbox (neither our image nor the runtime has one), DOCKER_HOST (or the extension's dockerPath setting), granted folders at the same paths in the view as in the app, the app's data at its own path.
- 2026-12-22T13:16Z Property (c), on our image (t-separate, 21 checks, all pass): instances A and B and the person's own Podman each list, inspect, exec into, remove and prune only their own containers and images.
  - A privileged container of A with --pid=host sees none of B's or the person's processes, and cannot signal them by number.
  - Shared, not separated: all three use the person's one range of 65,536 IDs (container root is the person's own user ID). Only the namespaces keep them apart.
- 2026-12-22T13:17Z Cost (d), on our image (probe.py, the same in VS Code's sandbox and in containers of its instance): what a container can do that the Flatpak app cannot.
  - Default container: make user namespaces and, inside them, mount namespaces and mounts (the core of it); chroot; setns; ptrace inside the container; keyctl on the session keyring; read the kernel log (syslog; dmesg_restrict is 0 on our image); AF_ALG sockets.
  - --privileged adds, all inside the instance's user namespace: every namespace kind at once, mounts and the new mount API, pivot_root, raw and packet sockets, AF_VSOCK, sethostname, personality, quotactl, add_key and request_key, io_uring, bpf calls (the kernel still refuses unprivileged BPF: unprivileged_bpf_disabled=2).
  - Refused everywhere: perf_event_open, fanotify, clock_settime, module loading, userfaultfd.
  - The Flatpak app has some that a default container lacks: io_uring, kcmp, AF_PACKET and AF_VSOCK sockets reach the kernel.
  - Seen on the way: socket(AF_BLUETOOTH) from inside the Flatpak sandbox loaded the kernel's Bluetooth modules (dmesg). Module autoloading by socket family is open to every app today.
- 2026-12-22T13:26Z Separation tightened, on our image: Podman keeps its pause process (the holder of the rootless user namespace) under $XDG_RUNTIME_DIR/libpod/tmp, whatever tmp_dir says. So at first every instance and the person's own Podman shared one user namespace, held by a process whose mount namespace sees the whole home.
  - Nothing reached it (an instance's own PID namespace hides that process), but it was one layer.
  - With a runtime folder of the instance's own, each instance has its own user namespace (seen: three instances, three namespaces, three pause processes inside each instance's unit). All checks were run again: 28, 21 and the rest pass.
- 2026-12-22T13:26Z Cost, on our image (VM, 4 cores):
  - Start to a socket that answers: 0.12 to 0.18 s, cold or warm.
  - Idle memory: the unit holds 100 MB anonymous. Of that, 39 MB PSS is the Podman service and 67 MB is two waiting 'podman unshare' processes of the trial's wrapper, which a real helper would not keep. Each running container adds about 21 MB for its pasta.
  - Disk: the empty store is 128 KB; alpine (8.4 MB) makes it 9.6 MB; python:3.13-alpine as well, 65 MB.
- 2026-12-22T13:26Z Socket activation works, on our image: a user socket unit holds the app's socket and nothing runs until the first connection (first answer 0.10 s). The service stops itself after 15 s idle; the next connection starts it again (0.15 s), with the store intact.
  - Needed: podman takes the socket from LISTEN_FDS only when it is given no address; catatonit passes the fd on.
  - Not solved: an idle stop ends the unit and so kills the containers that still run. The helper must stop on idle only when no container runs.
- 2026-12-22T13:26Z Lending an environment, tried on our image (t-lend): an environment is an instance of its own with its own view (here ~/user/work only), and its socket is placed in the app's runtime folder (envs/<name>/).
  - The person's side (a shell outside any sandbox, standing in for a terminal) started a container in it. From inside VS Code's sandbox, the same socket lists it and execs into it, beside VS Code's own instance.
  - Through the lent environment, VS Code reaches the environment's grant, not its own: ~/user/proj, which VS Code itself may read, is refused there.
  - So lending is a choice the person makes about one environment's files. Another app's runtime folder does not hold the socket.
- 2026-12-22T13:29Z Seen on the way, on our image: the person's own podman.socket is already enabled and listening, by our user preset (os/files/presets/10-rouge-user.preset). The system preset enables root's too. Spec 37 says the per-user socket is not turned on yet: the coordinator's to reconcile.
- 2026-12-22T13:29Z Removing an app's store: as the person, rm -rf of ~/apps/<id>/containers fails (layers are owned by the subordinate IDs). It works through the person's user namespace (podman unshare rm -rf) or as root. So clean-up at removal needs the helper, not Flatpak's --delete-data.
- 2026-12-22T13:29Z Trial finished; the result is reported to the coordinator, task left open for the coordinator.
  - Scripts and outputs stay in the trial's scratch folder (not committed): the helper (instance, view-unshare) and the checks t-view, t-flags, t-separate, t-editor, t-lend, t-activation, t-cost, probe.py.
  - Not verified: the Dev Containers extension itself in VS Code's window (the spec's own CLI was used, run by the editor's Electron); a GPU in an instance; x86_64.
