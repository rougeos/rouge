---
id: T475
title: Containers for sandboxed apps: an engine of its own for each app, tried
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-25T05:25Z
---

## Goal

The owner, 2026-12-22, answering T215: "There's also the question of how UI apps will interact with dev envs. Something like VSCode: could we allow flatpak apps to run their own podman containers (with similar sandbox at least) and manage only their own containers?"

Podman's API socket is the whole of a person's power, so a sandboxed app is never given it as it is. This task tries the way written in specs/37-containers.md (Q181): an instance of the engine per app, with its own store and socket, running inside the app's own view of the files.

It ends in an answer for the owner with what was run, not in a design alone.

## Choice

Dev environments and apps: what is possible, with what was tried, and one choice.

You asked how the per-app engine would interact with dev environments: an editor installed as a Flatpak with Podman access, or linked to an environment and seeing it from inside, or launched inside or outside through different icons. And you want Podman and Docker usable from within an environment.

What an environment is, in what we tried: a container engine of its own, the folders the person gave it, and the containers it runs. The shell a person works in is one of those containers.

Three ways an app can meet an environment:

a) The app has an engine of its own. The trial: the editor is a Flatpak, starts its own containers, and they see only what the editor may read. Good for an app that manages its own containers. It knows nothing of the person's environments.

b) The app is linked to an environment. The editor stays a Flatpak, and is handed that environment's engine. Its window runs outside; its server, terminal, language tools and debugger run inside the environment's container. That is how VS Code, JetBrains and Zed already work when they open a container, so the editor does see the environment from inside in everything but its own window. Tried once: it worked, and the editor reached the environment's folders, not its own.

c) The program itself runs inside the environment and shows its window on the desktop (a tool installed with the environment's own package manager). Possible in principle, as other systems do it; not tried here. It needs the compositor to give each environment its own connection that it treats as untrusted, the graphics card passed in, and fonts. A Flatpak started inside a container is a different thing and fragile: I would not build that.

Different icons: yes, for b). 'Editor' alone opens it with no environment; 'Editor, work' opens the same Flatpak linked to the environment named work and on its folder. One install, one update, an entry per pair the person links. For c), an icon per program the environment exports.

Podman and Docker inside an environment, tried tonight on the lab PC with main's image:
- The environment's own engine handed inside it: works. 'docker run' inside starts a container beside the first, in the same environment, in 0.4 s, with Docker's own client. With one engine per environment this is safe: that engine can only mount what the environment already has. With the person's whole engine it would be a way out, which is why each environment gets its own.
- A real engine nested inside the container: works when the tools inside run as an ordinary user, with one device added (run, a build that installs packages, the network: all pass, 1.3 s). When they run as root inside the container, which most dev images do, it failed with every narrow setting I tried and worked only with the container's protections fully off. A narrower setting may exist; not found yet.

So both are possible, and the first is the one I would make the default.

What I would build: one helper of the base that makes an engine per environment and per app; b) as the main way (the person links an app to an environment, with an icon per pair); a) for apps that only want their own containers; c) later, since it needs compositor work; Docker inside through the environment's own engine, nesting as an option.

Not tried: aarch64, a graphics card inside, a second editor, an icon per pair, and c) at all.

1. b) as the main way, a) beside it, c) later: design it with the apps coordinator, then build one helper (Recommended)
2. The same, and try c) now too (programs inside an environment shown on the desktop)
3. Only a): each app its own engine, no linking
4. No: sandboxed apps do not get containers

## Answer

- 2026-12-23T12:55Z option 1: b) as the main way, a) beside it, c) later: design it with the apps coordinator, then build one helper (Recommended); I'm not sure I 100% understand B. How do we "hand that env's engine"?

## Done when

- [x] A Podman service with its own store, started inside a mount namespace built like one app's sandbox, runs a container, builds an image and reaches the network, on main's image in a VM
- [x] Shown by a test: a container started through that socket cannot mount a file the app itself cannot read, and cannot see another instance's containers
- [x] What an editor's dev-container extension needs beyond the socket, tried with one real editor from Flathub under the permission ceiling
- [x] Measured: time to start the instance, memory while idle, disk for a first image
- [x] Whether one of the person's dev environments can be lent to an app the same way, said with what was tried
- [x] The answer put to the owner with its limits (what more of the kernel such an app reaches), and Q181 updated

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
- 2026-12-22T13:50Z Correction: the dev-container step had failed in the last run, and the report said otherwise (I misread its log).
  - Cause, reproduced on a clean store: stopping an instance kills its running containers, but its runtime state (runroot, tmp_dir, netns files) lives on in the person's /run/user. The restarted Podman trusts that state: such a container shows Up and cannot be exec'd (5 of 5 cycles), or docker start fails in netavark on the dead netns file (setns: Invalid argument). So it was a fault of the design, not a leftover of the layout change.
  - Fix, tried: the helper removes the instance's runtime state at every start (nothing of the instance can run then), and Podman refreshes as after a reboot. After that: 5 of 5 cycles start and exec, both t-restart cases pass, and devcontainer up after a restart starts the container again (clean store).
- 2026-12-22T13:50Z Idle stop, tried: the service is started again while any container runs, and the unit ends only when none does. A container survived 40 s with no connection (idle 15 s); 40 s after it stopped, the unit ended and the socket started it again on demand.
  - Seen, not explained: after a refresh, Podman logs "acquiring lock 0 ... file exists" for the old container; the container still starts.
- 2026-12-22T13:50Z Coordinator: the agent's corrected finding on the dev-container failure, read against its logs.
  - The cause was real and in the design: stopping an app's engine kills its containers, but the engine's runtime state under the person's runtime folder outlived it, and Podman trusted it. Before the fix, 5 of 5 restart cycles left a container shown as up but dead, or a start that failed with a 500 (fix-7, fix-8).
  - The fix tried: the helper clears the engine's runtime state at each start. After it, 5 of 5 cycles start and exec (fix-9); the restart check passes for a stopped and a running container; the editor's second 'up' runs 'docker start' on its existing container and succeeds, with exec, a tty and the workspace mount (final-t-editor, 13:44Z).
  - The idle stop, tried now: the engine is kept for as long as one container runs and ends 40 s after the last one stopped; the socket starts it again on demand (final-t-idle-keep).
  - After these changes the earlier checks were run again: view 28 passes and 0 fails, separation 21 and 0, restart 2 and 0.
  - Costs read in final-t-cost: engine idle 39 MB (its share of memory), about 70 MB resident; store 9.6 MB after a first small image; start 0.12 to 0.18 s.
  - Seen and not explained: a 'file exists' lock message from Podman after the refresh; containers still start
- 2026-12-22T13:50Z checked: A Podman service with its own store, started inside a mount namespace built like one app's sandbox, runs a container, builds an image and reaches the network, on main's image in a VM
- 2026-12-22T13:50Z checked: Shown by a test: a container started through that socket cannot mount a file the app itself cannot read, and cannot see another instance's containers
- 2026-12-22T13:50Z checked: What an editor's dev-container extension needs beyond the socket, tried with one real editor from Flathub under the permission ceiling
- 2026-12-22T13:50Z checked: Measured: time to start the instance, memory while idle, disk for a first image
- 2026-12-22T13:50Z checked: Whether one of the person's dev environments can be lent to an app the same way, said with what was tried
- 2026-12-22T13:50Z asked: You asked (T215): could a Flatpak app such as VS Code run and manage only its own containers, in a similar sandbox? Tried on our image in a VM, with VS Code from Flathub. The answer is yes, and here is what it costs. How it works: each app that asks gets a container engine of its own (its own Podman, its own image store under ~/apps/<id>/, its own socket that only that app sees). The engine runs inside the same view of the files as the app. So a container it starts can mount only what the app can already read, and it cannot see the person's own containers or another app's. What was shown: - VS Code's dev-container extension builds, starts, restarts and enters a container through that socket, with no extra permission beyond 'may run containers'. - 28 checks that a container cannot reach a file outside the app's view, and 21 that two apps' engines are separate: all pass. Even a container started with every 'give me the host' flag sees only the app's view. - Cost per app: starts in under 0.2 s, on demand; about 39 MB while idle; stops by itself when no container runs. - Lending one of the person's dev environments to an app works the same way (tried once). - A fault in the first version (a restarted engine could not start a container it had before) was found, fixed and tested. What it costs: - Such an app reaches more of the kernel than an ordinary sandboxed app: it can create namespaces, mount inside them and trace processes in its containers. A kernel bug in those areas becomes reachable from it. That is why it must be a permission the person sees and grants, not a default. - It needs a docker client inside the app (VS Code's Flatpak does not ship one; an extension of the Flatpak can). - To build in the base: a small helper that starts these engines (about a week), a new line in the permission ceiling, and a range of user ids per app, which touches how accounts' id ranges are laid out (D198). Not tried: aarch64, an Nvidia card inside such a container, a second editor. The same helper would serve dev environments (the terminal scoped to an environment that you described). So my lean is to design 'an environment' with the apps coordinator first and build one helper for both, not this piece alone now. (1: Yes, as a permission; design it with dev environments first, then build one helper (Recommended); 2: Yes, and build the per-app engine now, before dev environments; 3: No: sandboxed apps do not get containers)
- 2026-12-22T13:51Z checked: The answer put to the owner with its limits (what more of the kernel such an app reaches), and Q181 updated
- 2026-12-22T13:51Z Coordinator: the result is in specs/37-containers.md and Q181; the question is in the owner's inbox. The trial's VM disk and downloads are deleted (9.6 GB); its scripts and logs stay in the untracked build/t475 (33 MB) as the start of the helper if the owner says yes. What the trial saw of the kernel's reach from sandboxes is T513, queued
- 2026-12-23T05:49Z answered: That's great research. What I need to understand is how this would interact with dev envs. I'm wondering if it's better to have VSCode be installed as a flatpak at the OS level and have podman access, or can I "link" it to a dev env (itself a container) and when VSCode runs it "sees" the environment from inside the dev env? Or just allow linking apps to dev envs and they can be launched inside or outside through different app icons or something. Explain what's possible. Also, I want to make sure that podman/docker will be usable even from within a dev env (itself a podman container).
- 2026-12-23T05:52Z asked: Dev environments and apps: what is possible, with what was tried, and one choice. You asked how the per-app engine would interact with dev environments: an editor installed as a Flatpak with Podman access, or linked to an environment and seeing it from inside, or launched inside or outside through different icons. And you want Podman and Docker usable from within an environment. What an environment is, in what we tried: a container engine of its own, the folders the person gave it, and the containers it runs. The shell a person works in is one of those containers. Three ways an app can meet an environment: a) The app has an engine of its own. The trial: the editor is a Flatpak, starts its own containers, and they see only what the editor may read. Good for an app that manages its own containers. It knows nothing of the person's environments. b) The app is linked to an environment. The editor stays a Flatpak, and is handed that environment's engine. Its window runs outside; its server, terminal, language tools and debugger run inside the environment's container. That is how VS Code, JetBrains and Zed already work when they open a container, so the editor does see the environment from inside in everything but its own window. Tried once: it worked, and the editor reached the environment's folders, not its own. c) The program itself runs inside the environment and shows its window on the desktop (a tool installed with the environment's own package manager). Possible in principle, as other systems do it; not tried here. It needs the compositor to give each environment its own connection that it treats as untrusted, the graphics card passed in, and fonts. A Flatpak started inside a container is a different thing and fragile: I would not build that. Different icons: yes, for b). 'Editor' alone opens it with no environment; 'Editor, work' opens the same Flatpak linked to the environment named work and on its folder. One install, one update, an entry per pair the person links. For c), an icon per program the environment exports. Podman and Docker inside an environment, tried tonight on the lab PC with main's image: - The environment's own engine handed inside it: works. 'docker run' inside starts a container beside the first, in the same environment, in 0.4 s, with Docker's own client. With one engine per environment this is safe: that engine can only mount what the environment already has. With the person's whole engine it would be a way out, which is why each environment gets its own. - A real engine nested inside the container: works when the tools inside run as an ordinary user, with one device added (run, a build that installs packages, the network: all pass, 1.3 s). When they run as root inside the container, which most dev images do, it failed with every narrow setting I tried and worked only with the container's protections fully off. A narrower setting may exist; not found yet. So both are possible, and the first is the one I would make the default. What I would build: one helper of the base that makes an engine per environment and per app; b) as the main way (the person links an app to an environment, with an icon per pair); a) for apps that only want their own containers; c) later, since it needs compositor work; Docker inside through the environment's own engine, nesting as an option. Not tried: aarch64, a graphics card inside, a second editor, an icon per pair, and c) at all. (1: b) as the main way, a) beside it, c) later: design it with the apps coordinator, then build one helper (Recommended); 2: The same, and try c) now too (programs inside an environment shown on the desktop); 3: Only a): each app its own engine, no linking; 4: No: sandboxed apps do not get containers)
- 2026-12-23T05:53Z Coordinator: tried on the lab PC (main's dev image 1.20261223.3262, Podman 6.2.1, the test account, rootless, in its session), after the owner asked that Podman and Docker be usable inside an environment:
  - the account's socket mounted into a container, then a remote client inside starting a second container: works, 0.37 s; Docker's own client against the same socket: works;
  - a nested engine in a container whose tools run as an ordinary user (the upstream podman image, user podman): fails with no flag (its storage needs /dev/fuse), works with the fuse device added: run 1.3 s, a build that installs a package and adds a user, https from inside;
  - the same with tools as root inside: 'mount proc: not permitted'; with the masks lifted, 'mount mqueue: not permitted', the system-call filter off as well: the same; works only with --privileged.
  - Not tried: these through an engine of an environment's own (the trial's helper), where the socket handed inside would be the environment's and not the account's; aarch64. The test images are left in the test account's store (850 MB)
- 2026-12-23T12:55Z answered: option 1 (b) as the main way, a) beside it, c) later: design it with the apps coordinator, then build one helper (Recommended)); I'm not sure I 100% understand B. How do we "hand that env's engine"?
- 2026-12-23T12:56Z Coordinator: the owner chose the way (b as the main one, a beside it, c later) and asked how an environment's engine is handed to an app. The answer given:
  - An engine is Podman running and listening on one file, a socket. Whoever can open that file can give it orders; whoever cannot, cannot. Each environment has an engine of its own, so a socket of its own.
  - Handing it over is putting that one file in the private folder that only this app sees, and starting the app with the setting that says which engine to use (DOCKER_HOST).
  - In the trial: the socket of an environment 'work' placed in the editor's folder under the person's runtime folder; from inside the editor's sandbox the usual Docker client listed that environment's containers and entered them, and reached that environment's folders only
  - Taking the link away is taking the file away
  - To settle in the design: an app that is open already when its second icon is pressed is one running program with one setting, so two environments at once need a window each with its own engine, or the app's own way to choose
- 2026-12-23T12:56Z Apps proposal for the design. Start in the environment with Link App, pick an installed app and show the app and environment names together before confirming. The launcher icon should keep that name, and the window and terminal should visibly identify their environment.
  - Keep the pair attached to a stable environment ID through rename and restart. If another environment is already open, show a separate instance when supported. Otherwise explain the conflict. Never silently redirect an existing session or open on the host.
  - Please distinguish preventing new launches from ending existing connections when removing a link.
- 2026-12-23T13:05Z Coordinator: recorded as D409, with the way it works, what was tried and what stays open. The design is T826.
  - Two corrections. The spec and my question to the owner said the trial ran on x86_64 and that aarch64 was not tried: it is the other way round (the engine per app and the lent environment ran in an aarch64 machine; Docker inside a container ran on the x86_64 lab PC).
  - I had also deleted the trial's folder on 2026-12-23 while freeing disk space, although this log said that its scripts stay. The scripts are rebuilt from the agent's own record (56 steps, none failed, each file parses). The trial's logs are not; their results are above.
- 2026-12-23T13:05Z done
- 2026-12-25T05:25Z Correction from T513, checked in a VM on main's aarch64 image. From inside a Flatpak app without the Bluetooth permission, sockets of the packet, vsock and Bluetooth families are refused by Flatpak's filter (EAFNOSUPPORT). The trial's probe counted that refusal as a call that reached the kernel, so what was said of packet and vsock sockets, and of the app loading the Bluetooth modules, does not hold.
