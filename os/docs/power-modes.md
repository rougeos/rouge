# The power modes

Task T899. What the battery menu's modes are on Rouge, how a program reads and sets them, and which computers have none.

**Status: in the TEST and dev images.** The program is power-profiles-daemon 0.30, built from source (`rouge/power-modes.bst`). The unit, the bus's extra rules and one udev rule are ours (`os/files/power-modes/`).

## For who writes the menu

The daemon is on the system bus as `org.freedesktop.UPower.PowerProfiles`, at `/org/freedesktop/UPower/PowerProfiles`, with an interface of the same name.

| What you want | How |
| --- | --- |
| Which modes this computer has | the property `Profiles`: a list, each with its name under `Profile` |
| The mode now | the property `ActiveProfile` |
| Change it | set `ActiveProfile` |
| Know when it changes | the signal `PropertiesChanged` |

The names are `power-saver`, `balanced` and `performance`. Some computers have only the first two.

**A computer with no modes has no such name on the bus.** The question then fails at once with `org.freedesktop.DBus.Error.ServiceUnknown`. It is not a fault: show no modes.

So the rule for the menu is one: offer what `Profiles` lists, and nothing if the name is not there.

- Watch the name (`NameOwnerChanged`) rather than ask once. It can go for a moment and come back: on some laptops the firmware's part of the modes arrives after the start, and the daemon starts again to take it in.
- The daemon is running before anybody can sign in, so the first question at sign-in is answered.
- `PerformanceDegraded` is not empty when the computer cannot give its full speed (too hot, or on a lap).

Setting fails with `org.freedesktop.DBus.Error.AccessDenied` for anybody but the person in front.

## Which computers have modes

The daemon drives one or both of two things. The unit starts only if the kernel offers at least one.

| What the kernel offers | Which computers | Tried |
| --- | --- | --- |
| The processor's energy preference: `energy_performance_preference` under `/sys/devices/system/cpu/cpufreq/` | Intel with `intel_pstate`, AMD with `amd_pstate`, laptops and desktops | with an Intel processor's files made for the test |
| Its older form, `energy_perf_bias` under `/sys/devices/system/cpu/cpu*/power/` | older Intel | no |
| The firmware's platform profile, `/sys/firmware/acpi/platform_profile` | many laptops, few desktops | no: no machine of ours has one |

None of these exists in a virtual machine, or on Apple's processors with the kernel we use: no modes there.

Left to itself the daemon offers `power-saver` and `balanced` on such a computer too, by a placeholder that does nothing. Our unit switches the placeholder off.

## What a mode does

It writes the energy preference of every processor, and the platform profile where there is one. On Intel the preference is `power`, `balance_performance` or `performance`; on battery `balanced` writes `balance_power` instead, and the mode's name stays the same. On Intel it also sets the frequency governor to `powersave` when it starts, which is the kernel's own choice there; the preference is what the mode changes.

### Balanced on mains

**Proposed (T1575).** In `balanced`, on mains, the processor's preference is half the number that the daemon's `balance_performance` stands for on that processor. The mode's name stays `balanced`, and nothing changes for who reads or sets it. `power-saver`, `performance` and `balanced` on battery are the daemon's alone.

Why half: measured on one Intel processor, the whole gain in an app's frames is there at half, and at rest it costs nothing. Nearer to `performance` the frames gain nothing more and the rest costs power.

A program of ours does it, `rouge-lean` (`os/files/power-modes/rouge-lean.c`). The daemon has no setting for the values it writes and no hook, and we carry no patch to it. It writes when it starts, when the mode changes, when the computer goes to battery or back, and after a sleep; it never reads the preference back, so a value of ours does not disturb it, and its next write replaces it.

**The number is asked of the kernel, once at each start.** The number behind `balance_performance` differs between processors, and firmware can set its own. So the program gives one policy the numbers from 1 upwards until it reads back `balance_performance`, then leaves that policy with what the daemon writes at that moment. `intel_pstate` reads back a name for such a number. It says the two numbers in one line in the journal.

**AMD waits.** `amd_pstate` reads a number back as a number, so it does not say which one `balance_performance` is. There the program writes the policy back as it was and ends, and nothing is changed until we have measured such a processor. The same where half the number is one that reads back as a name.

- It writes its number where it reads `balance_performance` while the mode is `balanced` and UPower says the computer is not on battery.
- No mode writes a number, so what holds its number is its own: in any other state, and when it is stopped, that gets the value the daemon writes there.
- It looks a moment after each write to the preference by any program (a file watch), each signal of the daemon and of UPower, a wake from sleep, and a processor taken offline or brought back.
- It has no name on the bus and no socket, and keeps nothing.
- It runs only where a processor has `energy_performance_preference`: not on aarch64, in a virtual machine, or with `intel_pstate` or `amd_pstate` in passive mode.

**A program killed in the middle.** It is started again. A policy that holds its number is its own as before, and the daemon's next write replaces it in any case. One killed while asking for the number can leave the policy it asked on at any number: the next start writes what the daemon writes, and so does the daemon at its next write. If the daemon does not run at that start, the value stays until it does.

It runs as root with no capability, in a unit closed as the daemon's is, and can write only the `cpufreq` folder of `/sys`. `systemd-analyze security` gives it 0.5.

The daemon has three actions beside the modes: how some devices charge, and two of AMD's graphics settings, of which one changes the screen's colors. Our unit leaves all three out.

**The mode is forgotten at a restart.** The daemon writes it to `/var/lib/power-profiles-daemon`, which is in memory on Rouge, so each start is in `balanced`. Whether it should be remembered is not decided (T197).

## Who may do what

- **Set the mode: the person in front.** polkit's rule, as the daemon brings it: an active session at the screen. Another account, and a session in the background, are refused.
- **Read: every program of every account.** The mode and the list of modes.
- **A sandboxed app: nothing.** It has no system bus.
- **Hold a mode for as long as a program runs (`HoldProfile`): nobody.** The bus refuses it, with `ReleaseProfile` and `SetActionEnabled`. Nothing of ours uses them. If an app of ours needs a hold one day, ask the OS coordinator first (T899).
- **Say whether the modes mind the battery (`BatteryAware`): nobody but root.** A polkit rule of ours refuses it to the person in front, as Rouge does not offer it.
- **The daemon's old object, `/net/hadess/PowerProfiles`: nobody.** The bus refuses every call to it. The daemon also owns its old name, `net.hadess.PowerProfiles`, and stops if it cannot. That name leads to the same connection as the new one, so the bus cannot refuse it alone: a call by it to the new object is a call like any other, under the same rules.

## Why the bus does not start it

Most such daemons are started by the first question. Each way of doing that was tried on a machine with nothing to drive, and none tells the caller plainly:

| How | What the caller reads |
| --- | --- |
| started by the bus, the unit stopped by a condition, or by a check that fails | an error, after 25 s |
| started by the bus with no condition | most often an answer: `balanced`, and an empty list; then the daemon leaves |
| not started by the bus (ours) | an error, in 2 ms |

## The unit

It runs as root, because the kernel's files are root's, with no capability and in a user namespace of its own. It has no network, no devices, and sees no other process.

Of `/sys` it can write the platform profile and `/sys/devices/system/cpu`, less `smt`, `cpuidle`, `intel_pstate` and `amd_pstate`. It needs less than that: `cpufreq/policy*/` and `cpu*/power/energy_perf_bias`. The rest of each `cpu*` folder, `online` among it, stays open to it, because systemd takes no pattern there.

It uses 10 to 18 MB of memory, 64 MB at most.

It is ordered before `systemd-user-sessions.service`, which lets people sign in. A daemon that hangs, or a polkit that does not start, holds that up once, for 5 to 6 seconds.

- After 5 seconds it is killed, not asked to end. With a stand-in that ignores the order to end, the wait was 5.1 to 5.2 seconds. When it was asked first, as systemd does by itself, the wait was 95.7 seconds.
- It is then tried again about every 6 seconds, 20 times in all, for a little over two minutes. Nobody waits for those.

What that costs a start, by `systemd-analyze blame` in the Mac's VM with a processor made for the test (2026-12-23), eight starts each. The unit has changed since; side by side on a busier Mac the two cost the same.

| | Time |
| --- | --- |
| polkit running already | 36 to 51 ms |
| polkit started by it | 69 to 85 ms |
| the same, with the file caches dropped first | 87 to 108 ms |

A sign-in also waits for the machine area, which took 296 ms in that VM from the same moment. So the daemon should add nothing to it; that is worked out, not measured on a start of an image that carries it.

## The checks

**G15**, an image test in G7's machine (`os/tests/integrity.py`, `os/tests/power-modes-guest.py`). The daemon reads its files from another folder when `UMOCKDEV_DIR` names one, which is how its own tests work; the test gives it an Intel processor's files there. The rest is the image's own.

What no test shows:

- A real processor: by hand, on the lab machine.
- AMD, and the firmware's platform profile, on real hardware.
- The udev rule for a platform profile that arrives late: tried by hand with another device in its place.
