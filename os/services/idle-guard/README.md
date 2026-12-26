# rouge-idle-guard

The system's half of idle sleep (D166, D430; spec 22 section 12.8). logind does the sleeping (`IdleAction=suspend`); the desktop says when nobody is at a graphical session. This program:

- holds logind's `idle` inhibitor unless there is a graphical session and no other kind (a text console, a remote sign-in and no session at all keep the computer awake);
- writes `/run/rouge/sleep/idle-after`, the wait the desktop keeps, from the two times and whether the computer is on battery, and again at SIGHUP.

The times: `services/sleep/times` in the machine area, else the file of `/usr/lib/rouge/idle-times.d` that sorts last (`battery=600`, `plugged=1800`, or `never`). Where it is not running, the file is gone and `rouge-idle-hold.service` holds the inhibitor.

Units, udev rule and logind settings: `os/files/idle-guard`. Element: `rouge/idle-guard.bst`. Tests: `cargo test`, and integrity test G23 on a running image.

## Threats

- **Who reaches it:** nobody calls it. It hears logind's signals on the system bus.
- **What it can do:** hold an idle inhibitor, write its one file.
- **What it reads that others control:** logind's list of sessions (class, type, state, remote) and `/sys/class/power_supply`.
- **Where it cannot tell:** the computer stays awake.
