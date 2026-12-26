# rouge-idle-guard

The system's half of idle sleep (D166, D430; spec 22 section 12.8). logind does the sleeping (`IdleAction=suspend`); the desktop says when nobody is at a graphical session. This program:

- holds logind's `idle` inhibitor unless there is a graphical session and no other kind (a text console, a remote sign-in and no session at all keep the computer awake);
- writes `/run/rouge/sleep/idle-after`, the wait the desktop keeps, from the two times and whether the computer is on battery, and again at SIGHUP;
- reads and sets the two times for who asks: `com.rougeos.Sleep` (`com.rougeos.Sleep.varlink`) on `/run/rouge-idle-guard/socket`.

The times: `services/sleep/times` in the machine area, else the file of `/usr/lib/rouge/idle-times.d` that sorts last (`battery=600`, `plugged=1800`, or `never`). Where it is not running, the file is gone and `rouge-idle-hold.service` holds the inhibitor.

Units, udev rule and logind settings: `os/files/idle-guard`. Element: `rouge/idle-guard.bst`. Tests: `cargo test`, and integrity test G23 on a running image.

## Threats

- **Who reaches it:** every local process may connect. Each caller is checked (rouge-peer) before a byte is read; one message of 4 KiB at most, in 10 s; 4 connections a user and 16 in all, of which 8 may watch, on threads that do nothing else.
- **Who may set:** root, and a member of `wheel` outside a sandbox, by the groups the kernel gives for the connection (`SO_PEERGROUPS`): those of the sign-in. Any such program of an administrator may, without a password (D413: nothing but our own runs outside a sandbox).
- **What the worst caller gets:** the watchers' places, or its user's four connections. It cannot delay the inhibitor or the file.
- **What it can do:** hold an idle inhibitor, write its one file, save the setting.
- **What it reads that others control:** logind's list of sessions (class, type, state, remote) and `/sys/class/power_supply`.
- **Where it cannot tell:** the computer stays awake.
