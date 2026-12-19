---
id: T213
title: Services on the OS: how another team adds one, with the hardening and the caller check built in
status: in-progress
owner: os coordinator
area: os
created: 2026-12-18
updated: 2026-12-19T08:17Z
---

## Goal

Brick 5 of the plan (specs/os-plan.md): other teams will ship services on the OS (the desktop's helpers, Apple ecosystem integration services). What they need from the core is a written, working way to add one: the element, a unit template with the hardening we require, where its state and its secrets live (the user's config folder, the machine area, TPM-bound credentials), how it learns who is calling (the one checked rule from a socket's peer to a user and an app, as a small library: the part of T113 and T198 worth keeping), how it is tested in the VM suite, and what review a privileged one must pass. With a skeleton service that builds and passes.

## Done when

- [ ] A guide in os/docs and a skeleton service (system and per-user) that builds as an element and is tested in a VM
- [ ] The caller rule as a library with its tests, used by the account service and the skeleton
- [ ] The review rule for a privileged service written where service authors will read it

## Log

- 2026-12-19T07:57Z started
- 2026-12-19T07:59Z Inventory done (read): three services, three ways of each part. Account service: root, a capability bounding set, no mount namespace (its mounts must reach the host), its own one-line JSON on a 0600 root-only socket (who is calling = the file mode) plus Varlink userdb on a 0666 socket (SO_PEERCRED only, for per-UID limits); crates by cargo2 lists. Who (parked): a sysusers user with two ambient capabilities, ProtectSystem=strict and a syscall deny list, socket-activated Varlink, caller by SO_PEERPIDFD + cgroup + .flatpak-info O_PATH check. File index (parked): a user unit with @system-service, its own peer.rs with a different app-id rule (no launcher allowed). The compositor element already takes a repository at a pinned commit with cargo-vendor: the pattern for another team's service exists. Next: behaviour checks in a Mac VM of my own.
- 2026-12-19T08:08Z Tried in a Mac VM of my own (aarch64 dev image of run 50457118931, kernel 7.3.8, systemd 261.5): (1) a process of the user's, unsandboxed, moves itself into any cgroup of its own manager (into session.slice, or a scope named after a system app): the cgroup names a sandboxed app reliably but not one unsandboxed process from another of the same user; into system.slice it is refused. (2) SO_PEERPIDFD works, and PIDFD_GET_INFO on it gives the uid and the cgroup id with no /proc read. (3) With ProtectProc=invisible a service of its own user cannot read the caller's /proc/PID/cgroup (ENOENT). (4) RestrictSUIDSGID and DynamicUser both make openat2 fail with ENOSYS (confirmed). (5) A candidate unit (own sysusers user, no capabilities, ProtectSystem=strict, @system-service, PrivateNetwork, socket-activated) scores 0.4 in systemd-analyze security against the account service's 7.6, and runs. (6) StateDirectory=rouge/area/services/NAME and LoadCredentialEncrypted= of a TPM-only credential from the area both survive a restart and a reboot; systemd fixes the state folder's owner when the UID changes. (7) A RuntimeDirectory= of the socket's own folder deletes the socket at stop. (8) User units: ProtectSystem, ProtectHome, ReadWritePaths work (an implicit user namespace).
- 2026-12-19T08:10Z Also tried: StateDirectory= (and ConfigurationDirectory=) in a user unit fails with 238/STATE_DIRECTORY on our image: the user manager puts it under ~/.local/state, and the folder's root is root's and holds only apps, config, user (D25); the units' XDG_STATE_HOME points into config, the manager's own lookup does not. A per-user service has to name its folder under ~/config itself today, or the OS sets the manager's own XDG paths (not tried). Writing the proposal next.
- 2026-12-19T08:12Z Stage one written: build/services/proposal.md (gitignored). Form: element files here and sources by pinned ref for another team's service (as variants and the compositor); a system unit template that scores 0.4 in systemd-analyze security (own sysusers user, no capabilities, socket-activated, Varlink); one crate rouge-peer (os/peer) for the caller check, failing closed, with the rule that a sandbox only takes rights away; state and secrets in the machine area's services/NAME and the user's config/NAME. Questions: one for the owner (a sandbox is a restriction, never a grant), five for the coordinator. Nothing built; the VM build/mac-vm-services is stopped.
- 2026-12-19T08:15Z Stage two started on the coordinator's answers: branch base/services in build/worktrees/services
- 2026-12-19T08:17Z Per-user StateDirectory fix tried (about 15 min): an Environment= drop-in on user@.service fails (%h there is root's home, so the manager looked in /root/config); the session's variables given to the user manager through its PAM stack (systemd-user plus pam_env with our session-env.conf) work: StateDirectory, ConfigurationDirectory and CacheDirectory land in ~/config/xdg/state, ~/config/xdg/config and ~/config/cache, and the units' environment is unchanged (same values as the generator's). Ships as /etc/pam.d/systemd-user made at compose from freedesktop-sdk's file plus one line. Also: UIDs on the image: sysusers gives 966 to 987 today, counting down from 999; fixed ones 0, 5, 100, 65534; I reserve 850 to 899 for services. Kernel: CONFIG_SECURITY_YAMA is not set (CONFIG_LSM names yama, but it is not built); a user's process read and wrote another same-user process's memory through /proc/PID/mem.
