---
id: T2530
title: Polkit: authentication agent and generic auth_self policy for sandboxed Flatpaks
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T04:17Z
---

## Goal

Owner, 2026-12-28 (via flatpak-coordinator #18104): ensure Rouge OS supports OS-native user reauthentication for sandboxed Flatpak apps such as browsers and password managers.

Sandboxed Flatpak apps run with PR_SET_NO_NEW_PRIVS (blocking setuid PAM helpers) and cannot install root .policy files into /usr/share/polkit-1/actions/. Instead, they call org.freedesktop.PolicyKit1 over the system bus to trigger an OS-native password or biometric prompt without ever seeing the user's secret.

Provide:
- Full Polkit support (polkitd plus Rouge's own Polkit Authentication Agent wired to password / Touch ID / fingerprint via PAM, coordinated with Kit for the prompt surface).
- A default OS-provided Polkit policy / generic auth_self action that sandboxed Flatpak apps can call, plus evaluation of standard .policy actions for known high-demand apps (such as dev.ardia.linux.reauthenticate and 1Password's Polkit action ID) where apps require fixed action names.

## Done when

- [ ] polkitd and Rouge's Polkit Authentication Agent prompt for password or biometric reauthentication through PAM when a sandboxed Flatpak calls org.freedesktop.PolicyKit1
- [ ] A default OS-provided generic auth_self Polkit policy is shipped and verified from inside a sandboxed Flatpak (with PR_SET_NO_NEW_PRIVS)
- [ ] Fixed Polkit action IDs needed by high-demand Flatpaks (such as Ardia and 1Password) are evaluated and supported cleanly
- [ ] Security review confirms sandboxed callers never see secrets and cannot escalate beyond self-authentication

## Log

- 2026-12-29T04:09Z Verified exact Polkit action IDs from flatpak-coordinator (#18107):
  - 1Password 8.12.50 removed its legacy setuid helper and calls org.freedesktop.PolicyKit1 directly (EnumerateActions + CheckAuthorization) without probing /usr/share/polkit-1/actions/ on disk:
  - com.1password.1Password.unlock (auth_self)
  - com.1password.1Password.authorizeCLI (auth_self + org.freedesktop.policykit.owner)
  - com.1password.1Password.authorizeSshAgent (auth_self + org.freedesktop.policykit.owner)
  - Ardia's action ID: dev.ardia.linux.reauthenticate (auth_self).
  - Both Flatpaks already grant --system-talk-name=org.freedesktop.PolicyKit1.
- 2026-12-29T04:17Z started
