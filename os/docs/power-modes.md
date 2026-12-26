# The power modes

Tasks T899 and T1620. What the battery menu's modes are on Rouge, how a program reads and sets them, and which computers have none.

**Status: in the TEST and dev images.** The program is ours, `rouge-power-modes` (`os/services/power-modes/`, `rouge/power-modes.bst`), with our unit, bus rules, polkit action and udev rule (`os/files/power-modes/`). It was written from the kernel's documentation, the public description of the D-Bus interface and what can be seen from outside of power-profiles-daemon, which did this work before; it holds none of that program's source.

## For who writes the menu

The service is on the system bus as `org.freedesktop.UPower.PowerProfiles`, at `/org/freedesktop/UPower/PowerProfiles`, with an interface of the same name.

| What you want | How |
| --- | --- |
| Which modes this computer has | the property `Profiles`: a list, each with its name under `Profile` |
| The mode now | the property `ActiveProfile` |
| Change it | set `ActiveProfile` |
| Know when it changes | the signal `PropertiesChanged` |

The names are `power-saver`, `balanced` and `performance`. Some computers have only two of them: a laptop with no fan has no `performance`.

**A computer with no modes has no such name on the bus.** The question then fails at once with `org.freedesktop.DBus.Error.ServiceUnknown`. It is not a fault: show no modes.

So the rule for the menu is one: offer what `Profiles` lists, and nothing if the name is not there.

- Watch the name (`NameOwnerChanged`) rather than ask once. It can go for a moment and come back: on some laptops the firmware's part of the modes arrives after the start, and the service starts again to take it in. It also ends itself, and is started again, if it loses the bus.
- The service is running before anybody can sign in, so the first question at sign-in is answered.
- `PerformanceDegraded` is `lap-detected` where a ThinkPad's driver says so, and empty otherwise.
- `ActiveProfile` also changes when the firmware or a key changes the platform profile.

Setting fails with `org.freedesktop.DBus.Error.AccessDenied` for anybody but the person in front, and with `org.freedesktop.DBus.Error.Failed` for a mode the computer does not offer.

`Version` says `0.30`: the level of the interface that the service answers, for a program that compares it, not a version of ours. The rest of the interface is answered with what there is: `Actions`, `ActionsInfo` and `ActiveProfileHolds` are empty, `PerformanceInhibited` is empty, `BatteryAware` is true and cannot be set. The interface's old name, `net.hadess.PowerProfiles`, does not exist.

## Which computers have modes

The service drives one or both of two things. The unit starts only if the kernel offers at least one, and the name is taken only if that gives two modes or three.

| What the kernel offers | Which computers | Tried |
| --- | --- | --- |
| The processor's energy preference: `energy_performance_preference` under `/sys/devices/system/cpu/cpufreq/` | Intel with `intel_pstate`, AMD with `amd_pstate`, laptops and desktops | Intel on a desktop PC, 2026-12-26: three modes offered, each arrives on every processor, and a mode holds over a sleep. AMD on made-up files |
| Its older form, `energy_perf_bias` under `/sys/devices/system/cpu/cpu*/power/` | older Intel | on made-up files |
| The firmware's platform profile, `/sys/firmware/acpi/platform_profile` | many laptops, few desktops | on made-up files: no machine of ours has one |
| The same, on a computer without ACPI: a device under `/sys/class/platform-profile/` | Apple's laptops | on an M1 laptop, 2026-12-26: two modes offered, each choice arrives in the file, and back |

Where the ACPI file is there and cannot be had, the class device is looked for too. The interface names the processor's driver `intel_pstate` or `amd_pstate`, and any other by what cpufreq calls it.

With a processor to drive there are three modes. With a platform profile alone, the modes are those it has a choice for: `power-saver` is `low-power` or else `quiet`, `performance` is `performance`, and a profile without `balanced` is left alone. A computer with both writes both; where the profile has no choice for a mode it is put to `balanced`.

None of these exists in a virtual machine: no modes there.

## What a mode does

| | `power-saver` | `balanced`, on the charger | `balanced`, on battery | `performance` |
| --- | --- | --- | --- | --- |
| Energy preference | `power` | `balance_performance`; on Intel, the lean | `balance_power` | `performance` |
| Energy bias (0 speed, 15 saving) | 15 | 6 | 8 | 0 |
| Platform profile | `low-power` or `quiet` | `balanced` | `balanced` | `performance` |

The preference and the battery row hold for Intel and AMD alike. Where the driver chooses the frequency itself, a governor found at `performance` is set to `powersave`, because the kernel then takes no other preference; on AMD, `performance` mode takes the governor `performance` too, and leaving it sets `powersave`.

**The lean (T1575).** On an Intel processor, on the charger and in `balanced`, the preference leans more to speed than the kernel's `balance_performance`, so that what is drawn in short bursts is not slowed between them: half of the number that stands behind that name on this processor. No file of the kernel's says the number, so the service writes numbers to one processor, from 1, until the kernel reads one back as `balance_performance`, and puts the old value back. Where none does, where half of it has a name of its own, or where half is refused, `balanced` writes `balance_performance`.

**On battery** means that there is a battery of the computer's own and no charger that says it is online (`/sys/class/power_supply`). A charger is any supply there that is neither a battery nor a device's own, and says whether it is online. udev reloads the service when one comes, goes or changes.

A computer with a battery and no charger entry at all goes by whether the battery is draining, and no rule watches its battery: it stays as it is until something else has the service write (a change of mode, a sleep).

**A change made by the firmware** (a key, on some laptops) is followed: the mode changes with the platform profile, and the processors with it. A choice of the firmware's that stands for the same mode is left as it is, also at a start of the service; one that stands for a mode the computer does not offer is not followed.

**The mode is forgotten at a restart of the computer.** It is kept in `/run`, so a restart of the service alone keeps it. Whether it should be remembered is not decided (T197).

**After a sleep** the chosen mode is written again, the whole of it. What the firmware did to the platform profile during the sleep loses to what the person chose. The service hears of the sleep from login1 (`PrepareForSleep`); it holds no lock against the sleep.

**A processor that comes online** gets the mode: udev reloads the service. One that is gone is passed over. A reload writes only what does not read as the mode has it, so one that changes nothing writes nothing.

**A write that fails** when a person changes the mode puts the old mode back. If that fails too, the next event of any kind writes everything again.

## Who may do what

- **Set the mode: the person in front.** polkit's action `org.freedesktop.UPower.PowerProfiles.switch-profile`, ours: an active session at the screen. Another account, and a session in the background, are refused.
- **Read: every program of every account.** The mode and the list of modes.
- **A sandboxed app: nothing.** It has no system bus.
- **Hold a mode for as long as a program runs (`HoldProfile`): nobody.** The bus refuses it, with `ReleaseProfile` and `SetActionEnabled`. The service has no code for them. If an app of ours needs a hold one day, ask the OS coordinator first (T899).

## Why the bus does not start it

Most such services are started by the first question. Each way of doing that was tried on a machine with nothing to drive, and none tells the caller plainly:

| How | What the caller reads |
| --- | --- |
| started by the bus, the unit stopped by a condition, or by a check that fails | an error, after 25 s |
| started by the bus with no condition | most often an answer, with nothing in it; then the program leaves |
| not started by the bus (ours) | an error, in 2 ms |

## The unit

It runs as root, because the kernel's files are root's, with no capability and in a user namespace of its own. It has no network, no devices, and sees no other process.

Of `/sys` it can write the platform profile's one file and `/sys/devices/system/cpu`, less `smt`, `cpuidle`, `intel_pstate`, `amd_pstate`, `microcode` and `hotplug`. It needs less than that: `cpufreq/policy*/` and `cpu*/power/energy_perf_bias`. The rest of each `cpu*` folder, `online` among it, stays open to it, because systemd takes no pattern there. `/run` is read-only to it too, but for its own folder.

On a computer without ACPI (the Apple laptops) the platform profile is a file under its own device in `/sys/devices`. The unit names it by the class's link, `/sys/class/platform-profile/platform-profile-0/profile`: systemd follows the link and opens that one file (tried with the unit's locks on systemd 261 and another device's file). So a hardware variant adds nothing. A second profile device would not be offered: none is known.

It is ordered before `systemd-user-sessions.service`, which lets people sign in. A service that hangs at its start holds that up once, for 4 to 5 seconds. It is never given up: it is started again after 1 second, then less often, down to once a minute. polkit is not asked at the start, only when somebody changes the mode: one that does not answer then refuses the change after 20 seconds. At most two such questions of one account wait at once, and eight in all; a further one is refused at once.

**How often it starts at one boot: once.** A platform profile's driver that udev loads after the service has started makes it twice. The events that udev replays at each boot, for devices that are there already, carry `SYNTH_UUID` and are left alone by the rule.

The times and the memory measured for power-profiles-daemon (2026-12-23) are not measured again for this service.

## The checks

**The crate's own tests** (`cargo test`, run by the element): every row of the table, the order of writes, two modes, the lean and its ways to none, on battery or not, a change from outside, a processor gone and back, a sleep, the kept mode, a write that fails, the limits on questions to polkit.

**G15**, an image test in G7's machine (`os/tests/integrity.py`, `os/tests/power-modes-guest.py`). The test's drop-in puts folders of made-up files where the unit sees `/sys/devices/system/cpu`, `/sys/class` and `/sys/firmware`. The rest is the image's own.

By hand: `os/tests/power-modes-sleep.sh`, around a sleep on a real computer.

What no test shows:

- A real processor, and the lean on it: seen by hand on an Intel desktop PC on 2026-12-26.
- AMD, and the platform profile, on real hardware.
- A change made by the firmware, which made-up files cannot signal.
- The udev rules.
- A real sleep, and a processor taken offline and back.
- How often the service starts at a real boot: that follows from the rule, and is not measured.
