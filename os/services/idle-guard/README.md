# rouge-idle-guard

The system's half of idle sleep (D166, D430; spec 22 section 12.8). The desktop's compositor says when nobody is at a graphical session; this program:

- writes `/run/rouge/sleep/idle-after`, the wait the desktop keeps, from the two times and whether the computer is on battery, and again at SIGHUP; always a number, 1680 where no sleep follows, as open apps are updated once nobody is there;
- turns the computer off at an empty battery, also out of a sleep (below);
- orders the sleep (logind's `Suspend`) once all of this has held for `IdleActionSec` without a break: the desktop's word, somebody at a graphical session and nowhere else, no `idle` or `sleep` inhibitor, weak ones counted. With a time of `never`, only after a wake that nobody follows; with `IdleActionSec=infinity` (TEST images), never. logind's own idle action is off, so where this is not running nothing sleeps the computer;
- reads and sets the two times for who asks: `com.rougeos.Sleep` (`com.rougeos.Sleep.varlink`) on `/run/rouge-idle-guard/socket`.

The times: the image's file of `/usr/lib/rouge/idle-times.d` that sorts last (`battery=600`, `plugged=1800`, or `never`), with what has been set (`services/sleep/times` in the machine area) in its place. A setting that cannot be read or makes no sense is never on both.

Units, udev rule and logind settings: `os/files/idle-guard`. Element: `rouge/idle-guard.bst`. Tests: `cargo test`, and integrity test G23 on a running image.

## The empty battery (spec 22, P6; T2671)

The guard turns a computer off before its battery is empty (`src/battery.rs`). The numbers are a first proposal.

| Name | When | What happens |
| --- | --- | --- |
| warn | 10 % or less, or 15 minutes until it turns off at 30 % or less; stays until a charger, or 3 % more | `GetCharge`/`WatchCharge` say `low`; the words are the desktop's |
| turn off | 3 % or less, twice 10 s apart | logind's `PowerOff`, as a person's |
| with a charger online | 3 % or less and a battery that says `Discharging` at a rate, twice 60 s apart | the same |
| too low to stay asleep | 5 % or less at a wake with the lid closed, or at a wake by our alarm with nobody there | the same |

**What is read** (`/sys/class/power_supply`): batteries of type `Battery` that are present; a full one that waits for its turn counts with what it holds, and one that says `Charging` means a charger whatever the supplies say. A supply with `scope=Device` (a mouse) or of type `UPS` is not the computer's. A battery's percent is the higher of `capacity` and `energy_now/energy_full` (or `charge_…`), so one that lies low turns nothing off; one that lies high ends as today. Two are weighed by what each holds (two that count in different units weigh the same). Without a charger one must say `Discharging` for anything to be turned off. `minutes` are those until the computer turns itself off (3 %), 0 at or under it, from `power_now` (or `current_now`), absent where they are 0. They warn and never turn off: they come from the same counters as the percent, and one reading of the current jumps with the load. `capacity_level` and `alarm` decide nothing. **One battery that cannot be read, or a charger online with no battery draining: nothing is done**, and without a battery nothing ever is.

**A charger that gives too little.** The kernel's ACPI battery driver says `Discharging` with a charger online only where the firmware says so and the rate is not 0 (`drivers/acpi/battery.c`); at a rate of 0 it says `Not charging`. So a rate is asked for, and a minute, as a controller may be late after a charger is plugged in. Other drivers' words were not read.

**Inhibitors.** Back to sleep after our own alarm, no app's or person's inhibitor holds it, a full block of root's on `sleep` does. Turning off: delays are waited for, as logind does (a few seconds). A full (`block`) line on `shutdown` held by the system's own (root: firmware being written) holds the turning off for as long as it is there. Every other line, a person's full one and apps' `block-weak` ones, is passed over (`SD_LOGIND_SKIP_INHIBITORS`).

**Asleep.** A timer of the clock (`CLOCK_BOOTTIME_ALARM`, `CAP_WAKE_ALARM`) stands wherever there is a charge to judge. The guard holds a `delay` inhibitor on `sleep`, to read the lid and set it anew at the word of a sleep (at most a second); the kernel programs the RTC with it as the computer sleeps. It is half the time to 5 % at a drain of 5 % an hour, or, while it goes back to sleep after our alarm, at what the sleeps of 30 minutes or more showed (never below 0.3), and 10 minutes to 24 hours: from full, one wake 9.5 hours into each sleep, then about one a day at P3's drain; near the end a handful. A wake by it with enough left sleeps again after 10 s (asked again until a sleep begins). Somebody seen once ends that: the lid opened, or a graphical session whose own idle hint is false. A wake of the kernel's own (firmware's low battery, where it has one) is judged like any wake.

**Whose wake.** (A person's wake from a second before the alarm to 30 s after it reads as the clock's: the screen lights at the first touch.) `systemd-suspend.service` runs `woke-by` around the sleep (`files/idle-guard/rouge-woke-by`): where the guard's alarm was due, `/run/rouge/sleep/woke-by` holds `{"woke_by":"clock"}` before logind says `PrepareForSleep(false)`; else there is no such file. The desktop keeps the screen dark by it; the guard takes it too. A wake of the kernel's own (firmware's low battery, where it has one) is judged like any wake.

**Not done.** The screen is dark at such a wake only once the compositor reads that file. A computer whose clock cannot wake it only has the awake rule.

**Elsewhere** (from memory, not checked for this page): UPower's own defaults call 5 % critical and act at 2 %, below ours; systemd's suspend-then-hibernate wakes to hibernate at 5 %; Windows warns at 10 % and acts near 5 %; ChromeOS shuts down at a few percent, asleep too.

## Which system starts (T2351, D463)

The same program answers `com.rougeos.StartChoice` ([the calls](com.rougeos.StartChoice.varlink)) on `/run/rouge-start-choice/socket`, a second socket with connections and watchers of its own, so that its callers take none of the sleep part's: it runs for the whole computer already and knows who is an administrator. It writes nothing of the firmware and judges no rule of the loader's:

- An order is the name of a unit, `rouge-start-choice@WORD.service` (`os/files/update`): `look`, `default-ID`, `seconds-N`. One at a time, so that each caller hears what became of its own.
- The unit runs `rouge-update start-choice`, which owns what starts next. It holds the id against the loader's own list again, writes with `bootctl`, reads the variables back and leaves what holds in `/run/rouge/start-choice/state.json`.
- Whether a Windows' disk is there now, and its name, this program reads from `/sys/class/block` and udev's records; while somebody watches, it watches the latter.

Not said yet: that a computer does not do as it was set, for example where it starts Windows before our list. A field for that may be added to `Get` and `Watch`; a caller passes over fields it does not know.

## Limits

- A guard that starts again within two minutes of a wake with `never` stays awake: it did not hear the wake.
- Image times under three minutes are for tests only.
- Where the saved setting cannot be used, setting one time gives the other the image's.
- A key pressed in the same milliseconds as the order comes too late, as with logind's own idle action.

## Threats

- **Who reaches it:** every local process may connect. Each caller is checked (rouge-peer) before a byte is read; one message of 4 KiB at most, in 10 s; 4 connections a user and 16 in all, and root's own 4 besides; 8 of them may watch, on threads that do nothing else.
- **Who may set:** root, and an administrator outside a sandbox. Who is an administrator is asked anew at each call, and for each message to a watcher (`Caller::is_administrator`, rouge-peer). Where the answer does not come in 2 s it is no, and the same person's calls alone wait for it. Any such program of an administrator may, without a password (D413: nothing but our own runs outside a sandbox).
- **What the worst caller gets:** the watchers' places, or its user's four connections. It cannot delay the sleep or the file.
- **What it can do:** suspend the computer, turn it off (on the battery's word, which root's drivers give), wake it by the clock,  delay a sleep by at most a second, write its two files in `/run/rouge/sleep`, save the setting, and start the units above (as root it may ask systemd for any; it asks for these).
- **The start-up choice:** read by anyone, set as the times are. No text of a caller's goes into a unit's name but an id that equals one of the loader's list, of a fixed shape. A disk's name is the drive's own word: cut to 64 printable characters.
- **What it reads that others control:** logind's sessions, idle hint and inhibitors, and `/sys/class/power_supply`.
- **Where it cannot tell:** it orders no sleep.
