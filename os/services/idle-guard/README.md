# rouge-idle-guard

The system's half of idle sleep (D166, D430; spec 22 section 12.8). The desktop's compositor says when nobody is at a graphical session; this program:

- writes `/run/rouge/sleep/idle-after`, the wait the desktop keeps, from the two times and whether the computer is on battery, and again at SIGHUP; always a number, 1680 where no sleep follows, as open apps are updated once nobody is there;
- orders the sleep (logind's `Suspend`) once all of this has held for `IdleActionSec` without a break: the desktop's word, somebody at a graphical session and nowhere else, no `idle` or `sleep` inhibitor, weak ones counted. With a time of `never`, only after a wake that nobody follows; with `IdleActionSec=infinity` (TEST images), never. logind's own idle action is off, so where this is not running nothing sleeps the computer;
- reads and sets the two times for who asks: `com.rougeos.Sleep` (`com.rougeos.Sleep.varlink`) on `/run/rouge-idle-guard/socket`.

The times: the image's file of `/usr/lib/rouge/idle-times.d` that sorts last (`battery=600`, `plugged=1800`, or `never`), with what has been set (`services/sleep/times` in the machine area) in its place. A setting that cannot be read or makes no sense is never on both.

Units, udev rule and logind settings: `os/files/idle-guard`. Element: `rouge/idle-guard.bst`. Tests: `cargo test`, and integrity test G23 on a running image.

## Limits

- A guard that starts again within two minutes of a wake with `never` stays awake: it did not hear the wake.
- Image times under three minutes are for tests only.
- Where the saved setting cannot be used, setting one time gives the other the image's.
- A key pressed in the same milliseconds as the order comes too late, as with logind's own idle action.

## Threats

- **Who reaches it:** every local process may connect. Each caller is checked (rouge-peer) before a byte is read; one message of 4 KiB at most, in 10 s; 4 connections a user and 16 in all, and root's own 4 besides; 8 of them may watch, on threads that do nothing else.
- **Who may set:** root, and an administrator outside a sandbox. Who is an administrator is asked anew at each call, and for each message to a watcher (`Caller::is_administrator`, rouge-peer). Where the answer does not come in 2 s it is no, and the same person's calls alone wait for it. Any such program of an administrator may, without a password (D413: nothing but our own runs outside a sandbox).
- **What the worst caller gets:** the watchers' places, or its user's four connections. It cannot delay the sleep or the file.
- **What it can do:** suspend the computer, write its two files in `/run/rouge/sleep`, save the setting.
- **What it reads that others control:** logind's sessions, idle hint and inhibitors, and `/sys/class/power_supply`.
- **Where it cannot tell:** it orders no sleep.
