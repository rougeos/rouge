# 22. Sleep and power: a laptop that sleeps like a Mac

Status: **Partly decided.** Decided on 2026-12-14 (D135): the promises P1 to P10 are accepted as targets; the folder key stays in memory during ordinary sleep; a closed lid always sleeps, with no exception on mains power (a setting to exclude specific agents may come later; since 2026-12-26, D427: but it stays on while a monitor and the charger are both connected, and sleeps within 5 seconds when either one goes), which replaces option B of section 5.3; small power fixes may be carried in our kernel; the certified list becomes part of a certification programme (D136, spec 27); measurement equipment is deferred. Hibernation (section 5.1): decided on 2026-12-17 that swap on disk and hibernation are both needed, behind compressed memory (D165); how and when are open (task T086). Three sleep rules were decided the same day (D166, section 12.3); the times on 2026-12-26 (D430): a computer that nobody uses sleeps after 10 minutes on battery and 30 plugged in, and 2 minutes after a wake that nobody follows, and Settings can change that. The text below is the proposal as written before those decisions. Decided: sleep and power management on laptops are paramount and not traded away for anything else (D119, 2026-12-11). Everything else here is a proposal: the promises and their numbers, the policies, the measurement plan and the recommendations. When this was written, nothing was built and nothing had been measured by us on any machine; since then, section 11 records what was built (the suspend watchdog, crash logs kept across restarts, sleep tests SL1 to SL3 in every build) and section 12 what was measured on the lab desktop. This spec answers Q115. It relies on D13 (Nvidia on day one), D18 (built from source, our own kernel), D102 (the integrity guarantee), D106 (Secure Boot optional), D114 (systemd-homed behind our front end), D115 and D126 (snapshots), D116 (backups), D117 (first hardware), D120 (folders bound to the TPM) and D123 (systemd stays); see [open-questions.md](open-questions.md). Research date: 2026-12-11. Claims about outside projects carry links. Sources were read on that date unless marked **(recalled, unverified)**. Many hardware reports come from user forums; they are dated and labelled as such.

## Summary (one page)

**What "proper sleep" means.** Ten promises, each written as a test (section 1). The core ones: closing the lid puts the machine to sleep within 5 seconds, every time; it stays asleep in a bag; it loses at most 2.5% of its battery in 8 hours asleep; opening the lid shows the lock screen within 1 second, with Wi-Fi, Bluetooth, audio, displays and the fingerprint reader back within a few seconds; a battery that runs flat while asleep never loses saved work; and awake, idle battery life is within 10% of the best operating system on the same machine. The numbers are proposals, anchored on Microsoft's own certification target (5% over 16 hours) and on ChromeOS's design targets.

**Why Linux and Windows laptops fail at it.** Laptops no longer have a firmware-managed sleep state (S3). They now use "suspend-to-idle" (s2idle): the operating system puts every device and the processor into their lowest states itself, and the chip reaches its deepest state only if *every* device cooperates. One device driver, one firmware setting or one stray wake-up keeps the whole machine at several watts. Windows adds its own problem: Modern Standby lets software run while asleep, so machines wake and heat up in bags. Apple and ChromeOS succeed because they control or qualify the hardware and firmware, and treat each machine's sleep as something tested on every release (section 2).

**What we control.** The kernel and its configuration, the drivers and firmware files we ship, systemd's sleep policy, the compositor and shell, every background job of ours, what apps and agents may do, and which machines we call supported. We do not control the firmware, the embedded controller (the small chip that handles the lid, keyboard, fans and battery), or Nvidia's driver (section 3).

**What we know about the first machines (none of it measured by us).** Framework 13: every board generation is s2idle-only in practice; users report 0.5% to 5% an hour asleep depending on board, firmware, SSD, Wi-Fi card and expansion cards, which is 2 to 15 times our target. Alienware desktops: few reports, some bad (the machine powers off instead of resuming). Nvidia: workable since the 615 driver branch, with a known conflict with systemd. **Apple Silicon: sleep does not work under Linux on M3, and M4 and M5 are not supported by Asahi Linux at all.** The MacBook Air M5 cannot meet D119 today, and we cannot fix that ourselves (section 4).

**Conflicts with decisions already made** (section 5), with recommendations:

1. **Hibernation** is needed and not built (D165). Linux 7.4 refuses it under kernel lockdown, and the two series that would lift that are not merged. Recommended: prepare all of ours and take a series when it is merged (section 5.1, Q115). Until then, the protection against a flat battery is ChromeOS's: wake shortly before it and power off cleanly.
2. **The folder key stays in memory during ordinary sleep,** as macOS, Windows and ChromeOS all do. Locking the folder at sleep would rule out instant wake and fingerprint unlock under D120.
3. **Lid closed means asleep,** also while agents run, unless the machine is on mains power and the user has explicitly asked to keep agents running. Unplugging then sleeps it within 5 seconds.
4. **Snapshots and backups never wake a sleeping machine,** do nothing when nothing changed, and keep their expensive parts (thinning, cloud uploads on low battery) for mains power or a busy, awake machine.
5. **The compositor** must draw only on change, show the lock screen *before* sleep, power the display off, never defeat panel self-refresh, and never keep a discrete GPU awake.

**How we measure.** A small rig per machine: a controller that drives sleep cycles over the network, a smart plug for mains power, a USB-C power meter, and optionally a lid actuator. The kernel itself reports whether the chip reached its deepest state on every cycle and what woke it. A per-release gate runs 200 cycles and an 8-hour drain test on every qualified machine. A virtual machine can test the software path and nothing about power (section 6).

**Qualification.** Recommended: publish a short list of machines on which sleep is certified, as ChromeOS and Apple effectively do, and say plainly on any other machine that sleep is not guaranteed (section 7).

**First steps** (section 8): what can start now without hardware (kernel configuration audit, the sleep-policy service, the software-path tests in a VM, the rig design), then a Framework 13 baseline under Windows and under a stock Linux distribution before our own image, then our image, then Nvidia on the desktop.

## Terms used

- **Sleep, suspend:** the machine stops running but keeps memory powered, so it resumes where it was. Used interchangeably here.
- **S3 ("deep", suspend-to-RAM):** the older sleep state. The firmware powers almost everything off and brings the machine back. Few recent laptops offer it.
- **s2idle (suspend-to-idle, "S0ix", "Modern Standby" on Windows):** the operating system freezes software, puts each device in its lowest power state and idles the processor. The chip then drops into its deepest idle state on its own, if nothing prevents it. The machine never formally leaves the "on" state (S0).
- **Deepest idle state, hardware sleep:** the chip state in which almost everything is off. Intel calls it S0ix (SLP_S0); AMD calls it S0i3; Windows calls it DRIPS. **Residency:** the share of time spent in it.
- **Hibernation (S4):** memory is written to disk and the machine powers off; it resumes from the disk image. Costs nothing while off, but takes seconds and needs disk space.
- **Suspend-then-hibernate:** sleep first; hibernate after some hours or when the battery runs low.
- **Dark resume, dark wake:** the machine wakes briefly with the screen off to do a small job (check the battery, process an alarm) and sleeps again.
- **Wake source:** anything allowed to wake the machine: the lid, a key, a USB device, the network card, a timer.
- **Embedded controller (EC):** a small microcontroller on the mainboard, running vendor firmware, that handles the lid switch, keyboard, fans, charging and battery.
- **Drain:** battery lost while asleep, in percent of capacity per hour (%/h) or per 8 hours.
- **Inhibitor:** a request to systemd's login manager (logind) to delay or block sleep, idle or the lid action.
- **Lockdown:** the kernel mode, on in our signed image ([08](08-base-build.md)), that stops even root from changing the running kernel ([21](21-boot-integrity.md) section 2.4).

## 1. The promises, as tests

Every promise is a test that a script can pass or fail on real hardware. All numbers are **proposals**, to be confirmed or adjusted by the owner after the first measurements. "Qualified machine" means a machine on the list in section 7.

| # | Promise | Test and pass mark | Where the number comes from |
| --- | --- | --- | --- |
| P1 | **Lid closed means asleep.** | From lid close to the kernel entering sleep: ≤ 5 s. Deepest idle state reached ≤ 15 s after lid close. 0 failures in 200 cycles per release; 0 in 2,000 in a monthly soak. | logind's default cap on how long anything may delay sleep is 5 s ([logind.conf](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html), `InhibitDelayMaxSec=5`). ChromeOS's stress tool defaults to 10,000 cycles; Ubuntu certification asks for 30 ([suspend_stress_test](https://chromium.googlesource.com/chromiumos/platform2/+/master/power_manager/tools/suspend_stress_test), [Ubuntu 26.04 coverage](https://certification.canonical.com/docs/programmes/desktop/Desktop_Coverage_Guide_26.04/)). |
| P2 | **Asleep means deeply asleep.** | Hardware sleep residency ≥ 95% of the time asleep, on every cycle (`last_hw_sleep` against the sleep duration, section 6.2). | Windows' SleepStudy marks a sleep session green at ≥ 95% residency and red below 80% ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-sleepstudy)). |
| P3 | **Little drain.** | ≤ 2.5% of battery capacity in 8 h asleep (about 0.31%/h), lid closed, Wi-Fi known but asleep, no peripherals. Stretch goal: 1.5%. | Microsoft's certification test: ≤ 5% of design capacity over 16 h ([HLK test](https://learn.microsoft.com/en-us/windows-hardware/test/hlk/testref/36463e42-7d6e-408e-933f-dbf56ea41e65)). ChromeOS's design example implies under about 0.27 W ([ChromeOS battery overview](https://www.chromium.org/chromium-os/chromiumos-design-docs/chrome-os-battery-life-overview/)). Forum reports put healthy MacBook Airs at about 2% a night (user reports, [Apple Community](https://discussions.apple.com/thread/256210086)). Linux on a Framework 13 today: 4% to 40% a night (section 4.1). |
| P4 | **It does not wake in a bag.** | With the lid closed and no external display, the machine is never fully awake for more than 10 s at a time unless on mains with "keep running" on (section 5.3). Any wake that is not the user's (timer, power change) is a dark wake: screen off, back asleep within 10 s. Over an 8-hour test, total awake time ≤ 1 minute. A temperature guard powers off a closed machine that is warm and not on mains. | Windows' failure mode (section 2.6). ChromeOS's dark resume ([powerd](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/dark_resume.md)). The limits are ours. |
| P5 | **It wakes at once, with everything back.** | Lid open to the lock screen lit: ≤ 1 s. Known Wi-Fi network connected: ≤ 3 s. Paired Bluetooth devices reconnected: ≤ 5 s. Audio output working, external displays showing, and the fingerprint reader ready at the lock screen: ≤ 3 s. Measured every cycle in the gate. | No rigorous public measurement was found for any OS. macOS wake is widely described as instant **(recalled, unverified)**. Microsoft says Modern Standby resumes at least twice as fast as S3 ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-vs-s3)). These are our targets. |
| P6 | **A flat battery never loses saved work.** | Asleep with the battery near empty: the machine wakes in the dark before the battery is critical, takes a snapshot, and powers off cleanly (or hibernates, if that is ever enabled, section 5.1). Pulled to 0% in a test: on the next boot every file saved before sleep is intact and no filesystem needs repair. | ChromeOS powers off from sleep after a set time off mains ([shutdown from suspend](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/shutdown_from_suspend.md)); systemd's suspend-then-hibernate hibernates at 5% ([systemd-sleep.conf](https://www.freedesktop.org/software/systemd/man/latest/systemd-sleep.conf.html)). |
| P7 | **It lasts.** | A full battery stays asleep ≥ 10 days before the safe power-off of P6. | Follows from P3. ChromeOS: devices "usually support at least 14 days of standby" ([powerd](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/shutdown_from_suspend.md)). |
| P8 | **Awake, it is frugal.** | Battery life with the screen on at a fixed brightness and the desktop idle: within 10% of the best OS on the same machine (Windows on the Framework; macOS on a Mac). A light-use loop (web pages, a video, typing): within 15%. | Our target. The only same-machine Linux-against-Windows comparison found is informal ([Geeky Gadgets](https://www.geeky-gadgets.com/linux-vs-windows-11-battery-test/)). |
| P9 | **An idle desktop does nothing.** | Screen on, nothing changing: our compositor and shell make 0 wake-ups; the whole system's processor reaches its deepest package idle state ≥ 80% of the time. | The compositor proof already makes no wake-ups when idle ([02](02-desktop-environment.md) section 10.9). The 80% is a guess to be replaced by the Windows baseline. |
| P10 | **No sleep failure needs a hard reset.** | Across the gate's cycles: 0 hangs, 0 resets, 0 kernel warnings that are new since the last release. | Our bar. ChromeOS's stress tool fails a cycle on new firmware or kernel errors ([suspend_stress_test](https://chromium.googlesource.com/chromiumos/platform2/+/master/power_manager/tools/suspend_stress_test)). |

**Desktops** (the Alienware and the Mac mini) have no lid and no battery. For them, P1 becomes "sleeps after the idle delay, every time", P3 and P7 do not apply, and P5 and P10 apply unchanged.

**What the promises leave out on purpose.** Connected standby (receiving messages while asleep, as Windows and phones do) is not promised. It is the main source of Windows' trouble (section 2.6) and costs the drain budget.

## 2. Why sleep goes wrong today

### 2.1 S3 has gone; s2idle needs every part to cooperate

Until about 2019, laptop sleep was S3: the firmware powered the machine down and back up, and the operating system mostly stepped aside. Intel and AMD laptops now ship with s2idle only, built for Windows' Modern Standby. The Framework 13 is an example: every current board shows only `[s2idle]`, and the newest firmware advertises "S0 S4 S5 only" (forum reports, section 4.1). On AMD, a system supports one or the other, never both ([kernel AMD debugging guide](https://kernel.org/doc/html/latest/arch/x86/amd-debugging.html)).

Under s2idle, the operating system does the work the firmware used to do. It freezes programs, asks every driver to put its device into its lowest state, and idles the processor. The chip enters its deepest state only when every block on it, and every device on the buses, signals that it can. One device left in a higher state keeps the whole package awake. The machine looks asleep (screen off, fans off) while drawing several watts. This is the single most common cause of bad drain on Linux laptops.

### 2.2 Firmware and the embedded controller

The firmware's ACPI tables tell the kernel how to power each device down. Bugs there are common and the operating system cannot fix them, only work around them:

- A Framework 12 (13th-generation Intel) never reaches S0ix because its firmware keeps the SSD's port powered; drain is about 3% to 5% an hour, about 1% with a user's workaround, across three firmware versions with no fix (forum, [October 2026](https://community.frame.work/t/high-power-drain-when-suspended-due-to-acpi-table-with-workaround/85433)).
- A Framework 13 11th-generation board stopped reaching its deepest state after a firmware update (forum, [September 2026](https://community.frame.work/t/framework-13-11th-gen-intel-sleep-issues-on-firmware-3-25/84804)).
- The embedded controller decides what the lid does, what a key press does while asleep, and how the battery is reported. Its firmware is the vendor's and closed.

### 2.3 Drivers and devices that block the deepest state

Typical culprits in current reports, all on Framework machines:

- **SSDs:** one Core Ultra board drew 5 to 6 W asleep with one SSD model and under 1 W with another (forum, [2024](https://community.frame.work/t/fw13-ultra-s2idle-huge-power-draw/60714)).
- **Wi-Fi cards:** the MediaTek card in AMD Framework 13s has stopped suspend from completing, and has frozen machines on resume, on kernels from 6.12 to 7.0; the workaround is to unload its driver before sleep (forum, [2025](https://community.frame.work/t/framework-13-ryzen-ai-350-wont-suspend-in-linux-due-to-mt7925e/70830), [2026](https://community.frame.work/t/framework-13-amd-ryzen-5-7640u-s2idle-freeze-on-fedora-44-requires-cold-restart/82904)).
- **USB devices and expansion cards:** drain rises with USB-A and USB-C cards fitted, up to several percent an hour (forum, [2022](https://community.frame.work/t/tracking-high-battery-drain-during-suspend/3736), [2025](https://community.frame.work/t/what-sleep-modes-are-supported-by-framework-13-with-ryzen-300-series-cpu/73314)).
- **The display:** on AMD's Strix chips the panel itself can block hardware sleep ([kernel AMD debugging guide](https://kernel.org/doc/html/latest/arch/x86/amd-debugging.html)).

The kernel can tell which block was busy (section 6.2), so these are findable. They are not findable without the hardware in hand.

### 2.4 Wake sources

A machine that keeps waking up never stays deeply asleep. Known classes: spurious keyboard-controller interrupts, timer conflicts between two hardware clocks, GPIO pins left armed by firmware ([kernel AMD debugging guide](https://kernel.org/doc/html/latest/arch/x86/amd-debugging.html)); USB devices allowed to wake; Wake-on-LAN and Wake-on-WLAN; and the lid switch itself bouncing in a bag. Every wake source should be off unless we chose it.

### 2.5 GPU drivers, Nvidia in particular

- **Nvidia's driver** keeps video memory across sleep by copying it to a file, and historically relied on systemd services (`nvidia-suspend`, `nvidia-resume`, `nvidia-hibernate`) that write to the driver before and after sleep ([Nvidia README, 595.84](https://download.nvidia.com/XFree86/Linux-x86_64/595.84/README/powermanagement.html)). The open kernel modules can instead hook the kernel's own suspend notifications (`NVreg_UseKernelSuspendNotifiers=1`); reports say this became the default in the 615 branch (September and October 2026), though Nvidia's own README did not yet say so ([Nvidia forum](https://forums.developer.nvidia.com/t/ubuntu-24-fails-to-resume-after-hibernation-due-to-nvidia-issue/370371), [Linuxiac](https://linuxiac.com/nvidia-615-78-08-linux-driver-brings-vulkan-latency-wayland-fixes/)).
- **The conflict with systemd:** since version 256, systemd freezes every user session before sleep. That breaks Nvidia's sleep path, and the workaround, still needed with the 615 branch, is to turn the freeze off (`SYSTEMD_SLEEP_FREEZE_USER_SESSIONS=false`) ([systemd NEWS](https://raw.githubusercontent.com/systemd/systemd/main/NEWS), Nvidia forum above).
- **s2idle on Nvidia** needs a module option, support in the GPU and the platform, and has a documented failure-to-resume issue whose workaround is S3 ([Nvidia README](https://download.nvidia.com/XFree86/Linux-x86_64/595.84/README/powermanagement.html)).
- **Open reports:** a hard freeze when a laptop suspends 15 to 30 seconds after resuming, across driver branches 580 to 610 and kernels 6.17 to 7.0 (Alienware m18 R2, [Nvidia forum, August 2026](https://forums.developer.nvidia.com/t/hard-system-freeze-when-suspend-starts-15-30-s-after-s2idle-resume-rtx-4090-laptop-alienware-m18-r2-reproduced-on-580-173-02-610-43-02/381672)), and a 615 driver that stops suspend completing ([Nvidia forum](https://forums.developer.nvidia.com/t/nvidia-driver-615-78-08-preventing-system-from-reaching-suspend-state/387270)).
- **Integrated GPUs** have their own power features (panel self-refresh, section 5.5), with flicker bugs that lead distributions to turn them off.

### 2.6 What Windows Modern Standby does wrong

Modern Standby is s2idle plus a policy that lets software run while asleep: in "connected standby" the network stays up, store apps' background tasks run, and maintenance, updates included, may run on mains ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-vs-s3)). The result is machines that wake in bags and heat up; Dell's own FAQ tells users never to put a sleeping laptop in a bag ([Dell community FAQ](https://www.dell.com/community/XPS/FAQ-Modern-Standby/td-p/8362221), date not checked). Microsoft's answer has been to hibernate: in November 2026 it described an adaptive policy that hibernates sooner on low charge, after finding that 45% of sleeps starting above 90% charge still ended in hibernation ([Windows blog](https://techcommunity.microsoft.com/blog/windowsosplatform/a-dynamic-approach-to-sleep/4572688)). Microsoft's tooling is good: `powercfg /sleepstudy` names the top offenders of every sleep session ([Microsoft](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-sleepstudy)). **The lesson for us: let nothing run while asleep, and build the equivalent of SleepStudy into the OS.**

### 2.7 What Apple and ChromeOS do differently

- **Apple** designs the chip, the firmware, the power controller and the OS together, so there is no third-party firmware between the OS and the hardware. Background work is scheduled by the system, not by apps: apps declare work as deferrable and the system runs it when power, heat and load allow ([Apple, background activity](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/SchedulingBackgroundActivity.html)); timers are batched so many apps share one wake-up ([Apple, timer coalescing](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/Timers.html)); hidden apps are throttled ([App Nap](https://developer.apple.com/library/archive/documentation/Performance/Conceptual/power_efficiency_guidelines_osx/AppNap.html)). Apple's maintenance wakes on Apple Silicon are not documented in sources we could read **(recalled, unverified)**.
- **ChromeOS** runs on many vendors' hardware, but every model goes through Google's qualification, runs firmware Google builds from open source (coreboot), and has an embedded controller whose firmware Google maintains **(recalled, unverified as a current requirement; the qualification documents are not public)**. Its power daemon owns all policy; non-user wakes are dark resumes that never light the screen ([dark resume](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/dark_resume.md)); after a set time off mains it powers the machine off from sleep ([shutdown from suspend](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/shutdown_from_suspend.md)); and it stress-tests suspend in thousands of cycles in its labs, with hardware that can operate the lid ([servo](https://chromium.googlesource.com/chromiumos/third_party/hdctools/+/main/docs/servo.md)).

**What both have that a Linux distribution lacks:** a short list of machines, firmware that is known, and a sleep test that blocks a release. Section 7 proposes the same.

### 2.8 Hibernation as the safety net, and why we lack it

Windows and systemd both use hibernation to cap drain: sleep first, then write memory to disk and power off. Mainline Linux refuses to hibernate when lockdown is on, and there is no setting that changes that; details in section 5.1.

## 3. What we control, and what we do not

| Lever | Ours? | What we do with it |
| --- | --- | --- |
| **Kernel version** | Yes (D18) | We track freedesktop-sdk's stable series (7.3.x today, [08](08-base-build.md) section 8). New kernels carry most laptop fixes; staying current is itself a power policy. |
| **Kernel configuration** | Yes | Audit for laptops (section 8, step 1): AMD and Intel power-management controller drivers (`amd_pmc`, `intel_pmc_core`), the lid and button drivers, USB-C and Thunderbolt power management, NVMe power states, PCIe link power policy, the sleep debugging options. freedesktop-sdk's configuration targets virtual machines and the Flatpak runtime, not laptops ([07](07-from-source-base.md) section 4.6). Not checked yet. |
| **Kernel command line** | Yes, but one for all machines | It is signed into the UKI and cannot be changed at boot under Secure Boot ([21](21-boot-integrity.md) section 2.9). So per-machine quirks must come through other routes: kernel built-in quirk tables, driver options matched to the machine (modprobe and udev rules in the image), settings applied at run time by our power service, or signed command-line add-ons, which systemd's boot stub supports **(not tested in our setup)**. |
| **Kernel patches** | Possible | Our kernel element is our own copy ([08](08-base-build.md) section 8), so carrying a patch there does not touch freedesktop-sdk's elements. It does mean maintaining it across weekly kernel bumps, and a patch in the trust chain needs review. Owner question 7. |
| **Firmware files and drivers shipped** | Yes | `linux-firmware` from freedesktop-sdk, unpatched; Nvidia's open modules built and signed by us (D13). |
| **Firmware updates delivered** | Partly | fwupd and the vendor firmware service (LVFS) can install vendor firmware; the firmware itself is the vendor's. Whether Framework publishes every board's firmware there is **unverified**. |
| **systemd sleep policy** | Yes (D123) | logind's lid, button and idle actions; `sleep.conf` (sleep mode, whether hibernation is allowed); the user-session freeze; inhibitor policy. Behind our own power service (below). |
| **Compositor and shell** | Yes | Section 5.5: draw on change only, lock before sleep, display power, GPU power. |
| **Background work** | Yes, all of ours | Snapshots, backups, thinning, updates, indexing: one scheduler with power rules (section 5.4). |
| **What apps may do** | Yes | Flatpak apps reach logind only through the desktop portal's `Inhibit` call **(the portal's exact flags recalled, unverified)**. Policy: an app may prevent *idle* sleep (a video playing, a presentation), never *lid* sleep on battery. logind already ignores ordinary inhibitors for the lid by default (`LidSwitchIgnoreInhibited=yes`, [logind.conf](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html)). |
| **What agents may do** | Yes | Agents never talk to logind. They ask the agent manager, which asks our power service (section 5.3). |
| **Wake sources** | Mostly | We choose which devices may wake the machine: lid, power button, built-in keyboard and touchpad while the lid is open, our own timer for battery checks, mains plugged or unplugged (dark wake). Off by default: USB devices on laptops, the network card. Firmware can still wake the machine in ways the OS cannot turn off. |
| **Hardware list** | Yes | Section 7. |
| **Firmware (BIOS/UEFI), ACPI tables** | No | Report to vendors; work around in the kernel; refuse to certify. |
| **Embedded controller** | No | Same. Framework's EC firmware is open source **(recalled, unverified)**, which would help diagnose but not ship fixes. |
| **Nvidia's driver** | No | We build and sign their open modules; we choose the branch; we cannot fix it. |
| **Apple's firmware and Asahi's drivers** | No | We follow Asahi's kernel; we cannot make sleep work where it does not (section 4.3). |

**One owner for sleep policy.** Today these levers belong to several programs: logind, systemd-sleep, the compositor, Nvidia's services, power-profile daemons. We propose a single **power service** of ours (the name is a placeholder; it may be part of an existing service), running as a system service behind our own interface, as D123 requires for systemd. It decides when the machine sleeps, holds the only lid inhibitor, configures wake sources at each sleep, runs the low-battery dark wake (P6), applies per-machine quirks, records every sleep's report (section 6.2), and exposes one simple state to the shell ("will sleep when the lid closes", "staying awake for 2 agents, on mains"). It is the analogue of ChromeOS's powerd.

## 4. The first machines

**Nothing in this section is measured by us.** It is what others report, with dates. The point is to know where the risk is before the hardware arrives.

### 4.1 Framework 13 (x86_64)

- **All generations:** s2idle is the supported sleep; hibernation is "as is" ([Framework knowledge base, 2024](https://knowledgebase.frame.work/en_us/hibernation-on-linux-BkL1N5ffJg.md)). No official drain figures or per-board sleep table were found.
- **Reported drain under Linux** (user reports; Appendix A has the detail): from about 0.5%/h at best to 5%/h, with outliers far higher. Even the best reports are about 1.5 to 4 times our P3 target of 0.31%/h. The spread depends on board, firmware version, SSD, Wi-Fi card and expansion cards.
- **By board** (forum reports):
  - Intel 11th and 12th generation: S3 was offered on early firmware and later removed; one report of S3 making a 12th-generation machine unusable until the mainboard was reset. A recent 11th-generation firmware broke the deepest state.
  - Intel Core Ultra Series 1: drain dominated by the SSD model.
  - AMD Ryzen 7040 and Ryzen AI 300: s2idle only, by design; reports from 0.5%/h to 4%/h and worse; Wi-Fi card problems on resume.
  - Intel Core Ultra Series 3 ("Framework Laptop 13 Pro"): new; certified by Ubuntu ([Ubuntu certified](https://ubuntu.com/certified/platforms/15849)), well reviewed under Linux ([Phoronix](https://www.phoronix.com/review/framework-laptop-13-pro)); one report of resets on resume from s2idle on early firmware; display flicker with the default panel power features ([forum](https://community.frame.work/t/workaround-framework-13-pro-intel-core-ultra-series-3-screen-tearing-flicker-on-arch/83703)).
- **Not known:** which board the owner has or will buy (owner question 6); drain under Windows on the same board, which is our P8 baseline; fingerprint reader and lid behaviour per board (not verified today).

### 4.2 Alienware desktop with Nvidia (x86_64)

- No model is named yet (D117). Reports for recent Aurora models are few and not encouraging: an Aurora R16 that powers off instead of resuming, with either sleep state ([Fedora discussion, 2024](https://discussion.fedoraproject.org/t/silverblue-40-powers-off-when-trying-to-suspend/126877)); fans or liquid cooling that keep running in sleep or fail to restart after it (search summaries only, not opened).
- Desktops more often still offer S3, which sidesteps most s2idle problems **(recalled, unverified for Aurora)**.
- Nvidia's sleep path (section 2.5) is the main risk; the user-session freeze conflict applies.
- D119 is about laptops; on the desktop the bar is "sleeps when idle and wakes every time" (P1, P5, P10).

### 4.3 Apple Silicon (aarch64)

This is the largest finding of this research.

- **M3:** Asahi Linux supports M3 MacBooks since September 2026, but "sleep currently does not work due to limitations with the firmware-provided framebuffer", until full display-controller support lands ([Asahi, 2026-09-06](https://asahilinux.org/2026/09/m2-episode-1/)). Asahi's M3 feature table says otherwise; it is undated and contradicts the post.
- **M4 and M5:** not in Asahi's installer. On M4 the processor's idle instruction loses core state, an early blocker for any idle at all ([Asahi progress report, 2026-08-26](https://asahilinux.org/2026/08/progress-report-7-2/)). The M4 feature page lists suspend as "TBA" (search summary).
- **Upstream:** progress has slowed; the deep-idle driver cannot go into mainline in its current form because Apple's chips lack the firmware interface arm64 Linux expects (same report).
- **M1 and M2,** where sleep works: s2idle only, about 2%/h on an M2 against about 0% under macOS ([Asahi issue, 2024](https://github.com/AsahiLinux/m1n1/issues/382)); recent kernels cut idle power further (search summaries).

**Consequence.** The MacBook Air M5 cannot meet D119 under Linux today, and nothing we control would change that soon. The Mac mini M6 has no battery, so only P1, P5 and P10 apply, and those still depend on display-controller support that does not exist for M3 and later. This conflicts with D117 as a laptop target for sleep: owner question 5. Other agents are working on Mac compatibility; this finding should reach them.

## 5. Conflicts with existing decisions

### 5.1 Hibernation: needed, not built (brought up to 2026-12-29)

**Decided.** Hibernation and swap on disk are both needed (D165, 2026-12-17), and work on hibernation goes on. **Which way: our own (D571, 2026-12-30),** swap files and a hibernation file on the main partition, both encrypted, as macOS has them; in trial in virtual machines (T2713, T2785). Swap takes at most twice the memory and a quarter of the disk, and stops when a person has 10 GB left free (D583, [26](26-account-service.md) section 10). Until that is built and measured, the rest of this section describes what there is. The room is made at installation: a partition last on the disk, as large as the memory, 8 to 32 GB, none on disks under 128 GB (D426). [04](04-state-model.md) once dropped hibernation in v1; that no longer holds. **Open (Q115):** which way, and by when.

**What stops it.** Mainline 7.4, our kernel (`os/elements/kernel/linux.bst`), refuses to hibernate and to resume under lockdown, whatever the swap is: `hibernation_available()` in `kernel/power/hibernate.c` at tag v7.4 (read 2026-12-29). The same function refuses it while a program holds `memfd_secret` memory. We run lockdown in `integrity` mode, with Secure Boot on or off, and turning it down would break D102.

#### The work upstream on 2026-12-29

Nothing is merged, and we found no distribution that ships either series.

| | Signed images, key made in the TPM | Encrypted snapshots |
| --- | --- | --- |
| Who | Matthew Garrett; the TPM maintainer Jarkko Sakkinen is testing and rebasing it | Sean Rhodes, with a patch by Evan Green |
| Last posted | RFC of 17 patches, [8 October 2026](https://lwn.net/ml/linux-pm/20261008132532.1155166-1-matthewg@nvidia.com/). No second version found | [v3, 17 September 2026](https://lwn.net/Articles/1095021/) |
| Size | 32 files, +3,206 −36 ([Sakkinen's branch](https://git.kernel.org/pub/scm/linux/kernel/git/jarkko/linux-tpmdd.git/log/?h=hibernate), head of 23 December) | 16 files, +1,683 −32 |
| Where | TPM driver, EFI boot stub, `kernel/power` | `kernel/power`, one new 950-line cipher file; also the block layer and swap |
| Review | Active: Sakkinen, James Bottomley; Neal Gompa asked about swap files. No word found from the power management maintainer | No reply in the archive after 103 days |
| Said against it | A second version is needed ([LWN, 6 November](https://lwn.net/Articles/1103190/)). One 2019 laptop's firmware does not close the TPM register it relies on. What happens when a program writes to that register was still being discussed ([18 November](https://www.mail-archive.com/linux-integrity@vger.kernel.org/msg06859.html)) | Nothing. The author says TPM policy, freshness and recovery are left to early boot, and tested it with Secure Boot off and lockdown set by hand |
| Near our kernel | No: merged onto v7.4, 6 files conflict (tried 29 December). The branch sits on the 7.5 merge window | Not tried. Written before 7.4 |
| Encrypts | **No.** It proves who wrote the image. It stays refused under lockdown `confidentiality`; `integrity`, ours, is allowed | Yes |

A third proposal ([RFC, March 2026](https://ratatoskr.run/linux-pm/2026/03/3474050/t)) is not a candidate: a tester reported on 8 October that it neither applied nor encrypted. Older attempts (2015 to 2022) stalled ([LWN](https://lwn.net/Articles/893963/)). No series is in the 7.5 merge window as far as we saw, so a merge before Linux 7.6 is not to be expected, and may be much later (our estimate).

#### What each needs from us

| | Signed images | Encrypted snapshots |
| --- | --- | --- |
| TPM | 2.0, owner and endorsement passwords empty, firmware that extends PCR 5 as it hands over; one reserved NV index, not yet allotted; a virtual TPM device is refused | Our own policy: early boot unseals a seed and hands it to the kernel once per start |
| Key | The kernel makes it for one image and destroys it | A random image key, wrapped with our seed |
| Early boot | Nothing new for the signature; the swap must be opened before resume | A program of ours to unseal the seed and to read and write the image through `/dev/snapshot` |
| Encryption by us | **All of it:** dm-crypt under the swap | Only of the swapped pages |
| Replay of an old image | To be tested | Ours to prevent |

**Common to both, and ours whatever happens:**

- **The swap's key must outlive a hibernation.** The image goes into free room of the swap, beside pages already swapped out, and both must be readable after power off. A key from `/dev/urandom` at each start that is never kept, as planned for swap alone, cannot do that, and dividing the partition does not help: the swapped pages are lost all the same. The key is still new at each start, but we must be able to seal it to the TPM when hibernating, unseal it once in early boot, and destroy the sealed copy.
- **That seal needs the signed boot policy** and the encrypted TPM session, neither built yet ([04](04-state-model.md) section 3.6).
- **Resume comes before any file system of ours is mounted,** writable or for repair: the image holds the mounted state, and a changed disk under it is corrupted ([kernel, swsusp](https://docs.kernel.org/power/swsusp.html)). So it runs in the initramfs, before the machine area, the root and the users' folders. The resumed system was verified when it first started.
- **Same kernel.** An update staged or made default between hibernation and resume must not be what starts: before hibernating, the next start is fixed to the running UKI, or hibernation is refused. An image that cannot be resumed is discarded and the start is an ordinary one: open work is lost as in a crash.
- **Secure Boot off (D106).** A TPM policy then cannot tell our system from another that repeats its measurements (our reasoning). Proposed: hibernation is not offered, and Settings says why.
- **The lock screen** shows after resume.

#### What else is in the way

- **Nvidia.** With the open modules, which we ship (620.85.02), the driver saves video memory by itself, by default to memory, which makes the image larger ([README](https://download.nvidia.com/XFree86/Linux-x86_64/620.85.02/README/powermanagement.html)). A user reports resumes that fail in the driver, with a 580 one ([forum](https://forums.developer.nvidia.com/t/ubuntu-24-fails-to-resume-after-hibernation-due-to-nvidia-issue/370371)). Only a test on the hardware answers it.
- **Users' folders held open.** Their keys are in memory (D135), so they are in the image; this is why it must be encrypted. The folders are encrypted files on the root file system: freezing and resuming that stack is to be tested.
- **zswap** can stay: what it holds is memory, or already on the swap. zram cannot hold an image, so a computer without the partition does not hibernate.
- **Firmware** that hands over a different memory map at resume makes the kernel refuse the image ([a Framework 16 report](https://community.frame.work/t/fw16-hibernation-fails-to-resume-firmware-presenting-different-memory-map-every-boot/83015)). The list of qualified machines (section 7) has to test it.
- **Room.** The kernel needs about half of memory free to make the image and aims it at two fifths ([sysfs ABI](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-power)). With the swap already full there may be no room, and the computer must power off cleanly instead.

**What a person sees** (estimate, nothing measured by us). A 16 GB computer writes not 16 GB but at most about half, by default about 6 GB before compression: some 3 to 10 seconds to power off at 1 GB/s of encrypted writing. Coming back is a whole start (firmware, loader, early boot) plus reading the image: some 10 to 30 seconds, then the lock screen. The one public figure we met: 5.4 GB read in 3.2 seconds, in a [user's log](https://forums.developer.nvidia.com/t/ubuntu-24-fails-to-resume-after-hibernation-due-to-nvidia-issue/370371) (May 2026).

**Apple Silicon.** We found no statement by the Asahi project. A third-party fork of its kernel took one change on hibernation in December 2026 and has [a second open](https://github.com/aurora-silicon/linux/pull/8795), marked untested (read 29 December). These Macs have no TPM (recalled, unverified), so neither series would serve them as it is. The owner wants hibernation there too (2026-12-29). The Mac work looks first at whether its drivers bear it, and at what can keep the key there in the TPM's place.

#### Ways to it

| Option | What it gives | What it costs and risks |
| --- | --- | --- |
| **A. Prepare all of ours now; take the series when it is merged** | Hibernation soon after the merge; until then a clean power-off before the battery is flat | No date. If nothing merges, nothing arrives |
| B. Carry the signed-image series now | Hibernation in some months | 3,200 lines not through review in the TPM driver, boot stub and resume path; conflicts to solve and redo at each kernel move; its measurements and NV index may change, so the second version breaks images and perhaps policy |
| C. Carry the encrypted-snapshot series now | Encrypted in the kernel; smaller | 1,700 unreviewed, unanswered lines of cryptography, and our own image writer and TPM handling, on a design upstream may never take |
| D. A, and help the review upstream | May bring the merge nearer: we test on our image and hardware and report | People's time; it makes the project visible there. The owner's call, each time |

**Recommendation: A, and D if the owner allows it.** The signed-image series has the TPM maintainer's work behind it and is the likelier to merge. Carrying it early puts code nobody has finished reviewing where D102 rests. Look again at each kernel move, and ask the owner again if no second version is posted by the move to Linux 7.6.

#### What to build now, in order

1. **A flat battery powers off cleanly** (P6): wake before critical, save, power off. Test: a virtual battery in a VM; then a laptop.
2. **Swap on disk** with a key of the kind above. Test: in every build, with the partition; the key is nowhere on the disk.
3. **Hibernate and resume in a VM**, with the test image at lockdown `none`, never a product image: resume before any mount, in the initramfs; running work is still there; the disk checks clean after.
4. **The key's seal** to the signed boot policy, in a VM with swtpm. Tests: a changed boot, another system, a second resume of a copied disk and a changed image are all refused.
5. **Updates:** hibernate with an update staged: the running system comes back, then the update applies.
6. **The policy:** sleep, then hibernate after a time or at low battery ([systemd](https://www.freedesktop.org/software/systemd/man/latest/systemd-sleep.conf.html) has `suspend-then-hibernate`); refuse without the partition, the TPM or room, and say why.
7. **The series,** when taken: steps 3 to 5 again under lockdown, then the Framework 13, then Nvidia, 100 cycles each.

### 5.2 Does a user's key stay in memory during sleep? (D120)

Written before D134: our own service ([26](26-account-service.md)) replaced homed, so what is said here of homed's lock is what homed offers, not what the image runs.

**Mechanics.** systemd-homed can lock a user's folder when the machine sleeps: it suspends the encrypted volume, wipes its key from memory and freezes the user's programs; anything touching the folder stalls until the user authenticates again ([homectl](https://www.freedesktop.org/software/systemd/man/latest/homectl.html)). It is off by default and chosen per session, through the `suspend=` option of homed's PAM module ([pam_systemd_home](https://www.freedesktop.org/software/systemd/man/latest/pam_systemd_home.html)); the desktop must then show a lock screen that re-authenticates through homed. Proposed integration work in systemd and GNOME for this was closed without merging in April 2026 (systemd PR #31796, per its API record; GNOME's state not confirmed).

**What locking at sleep would cost us under D120.** Unlocking a folder needs the password passed through the TPM ([21](21-boot-integrity.md) section 3.4) and then the deliberately slow key derivation that protects LUKS keyslots, which takes on the order of a second or two by design **(cryptsetup's default, recalled, unverified for homed)**. So on every wake:

- the user must type the password; a fingerprint cannot unlock, because it yields no secret;
- the desktop is unusable for that derivation time after typing it;
- every other signed-in user is locked too, and must re-authenticate when switched to;
- agents and backups of locked users cannot run until then.

That contradicts P5 (instant wake, fingerprint ready).

**What the others do:**

- **macOS:** the FileVault key is held in the Secure Enclave and not exposed to the processor; files of ordinary protection stay available while the volume is mounted, and the strictest class is dropped only when the user logs out ([Apple, Data Protection classes](https://support.apple.com/guide/security/data-protection-classes-secb010e978a/web)). The option to destroy the key on standby is reported as not really supported on Apple Silicon (developer forum, search summary only).
- **Windows:** BitLocker does not ask for re-authentication on resume from sleep; Microsoft suggests hibernation instead of sleep where stronger protection is wanted ([Microsoft, BitLocker countermeasures](https://learn.microsoft.com/en-us/windows/security/operating-system-security/data-protection/bitlocker/countermeasures)).
- **ChromeOS:** keeps keys in memory during suspend **(recalled, unverified)**.

**What keeping the key risks.** A thief with a sleeping laptop faces the lock screen, with the key in memory. Attacks then go through memory: cold-boot (chilling and reading RAM) and direct memory access through Thunderbolt or PCIe. Mitigations exist in hardware and the kernel. The IOMMU is switched on in every image, so that a device reaches only the memory its driver gave it (`os/files/bootc/75-rouge-device-memory.toml`, tested as DM1, T1673). Others are Thunderbolt device authorisation, and memory encryption on some processors **(recalled, unverified per machine)**. This is the same exposure every mainstream laptop OS accepts.

**Options:** keep the key (A); lock at every sleep (B); keep for a few hours, then wake in the dark, lock, and sleep again (C); keep by default, with a per-user "lock my folder when the computer sleeps" setting (D).

**Recommendation: A now, D later.** Keep the key during ordinary sleep, as macOS, Windows and ChromeOS do; the key is gone anyway once P6's safe power-off happens. Offer per-user secure sleep later, once homed's lock path is proved with our sign-in screen. Option C is attractive (the risk is a laptop stolen while asleep for a long time) but adds a dark wake and the lock-screen work of B; consider it after v1. The state model's recommendation ("keep the key in memory, with secure suspend as an option") already says this; D119 confirms it.

### 5.3 Agents, sleep and a closed lid on mains

**What is written.** Agents run while their user is signed in or locked; sleep freezes them and harnesses resume afterwards ([05](05-agent-runtime.md) section 2). Network streams to model providers time out while frozen.

**The tension.** An owner who starts a long agent task and closes the lid expects it to keep going, at least when plugged in. P1 says a closed lid means asleep. The danger case is the one Windows gets wrong: unplugged and put in a bag while still running.

**Options:**

| Option | Lid closed, on battery | Lid closed, on mains | Cost |
| --- | --- | --- | --- |
| A. Always sleep | Sleeps | Sleeps | Agent work stops whenever the lid closes |
| **B. Explicit keep-awake on mains** | Sleeps | Stays awake with the display off *only* if the user turned on "keep running while plugged in" (in the agent manager or the shell), and agents are running | Needs a visible state in the shell and a guard on unplug |
| C. Automatic: stay awake while any agent runs on mains | Sleeps | Stays awake whenever agents run | Surprising; easy to bag a warm, running machine after unplugging |
| D. Dark wakes for agents | Wakes periodically to let agents progress | Same | The Windows mistake. Not proposed. |

**Recommendation: B.** Rules:

- Only our power service holds the lid inhibitor; agents and the agent manager ask it.
- Keep-awake ends, and the machine sleeps within 5 seconds, when mains power is removed, the battery is below 20%, or the machine is hot with the lid closed. It also ends when the last agent finishes, after which the machine sleeps.
- Before sleeping, harnesses get a short delay (within logind's 5 s) to reach a resumable point; then their environments are frozen.
- On desktops (no battery), running agents keep the machine from idle sleep by default; that does not touch D119.

The promise P1 then reads: "lid closed means asleep, unless on mains power and the user has asked agents to keep running". P4's bag test is unaffected because unplugging always ends keep-awake.

### 5.4 Snapshots and backups while idle, asleep or on battery

**What is written.** Snapshots every 15 minutes, kept in tiers (D115, D126); thinning deletes snapshots in small batches while the user is idle, because deletions stall writes for seconds ([09](09-agent-safety-snapshots.md) section 5.1). Backups hourly while signed in; on battery unless below 20% ([20](20-backup.md) section 6.1).

**Rules proposed:**

1. **Never wake a sleeping machine** for snapshots, thinning or backups. systemd timers do not wake the machine unless asked to (`WakeSystem=` is off by default) **(recalled, unverified)**; ours never ask.
2. **Do nothing when nothing changed.** A snapshot timer that finds the subvolume's generation number unchanged returns at once ([09](09-agent-safety-snapshots.md) section 1.4 proposes this). An idle machine then makes no disk writes for history.
3. **Coalesce timers.** Every background job of ours runs on one scheduler with slack in its timing, so jobs share wake-ups, as Apple asks of apps.
4. **On resume, catch up once,** not once per missed interval, and not in the first seconds after wake, so that P5 is not slowed.
5. **At sleep entry,** take one snapshot if anything changed since the last, within the sleep delay. It gives P6 a consistent point. If it cannot finish within about 2 seconds it is skipped; sleep is never delayed past logind's limit. The proof measured snapshot creation at up to 1.3 s under heavy write load ([09](09-agent-safety-snapshots.md) section 1.3), so this needs measuring on real hardware.
6. **Thinning only on mains, or awake and idle with battery above 50%;** never right before sleep.
7. **Backups:** as [20](20-backup.md), plus: none during dark wakes; none in the first minute after resume; on battery below 30%, local drives only.

None of these change a decision; they refine how D115, D116 and D126 run. The numbers are proposals.

### 5.5 The compositor and shell

[02](02-desktop-environment.md) section 10.9 already lists the rules: no work when nothing changes, draw only on damage, animation from the display's frame callbacks, timers stopped when the screen is off. Added here, from the sleep side:

- **Lock before sleep.** On logind's "preparing for sleep" signal, draw the lock screen and present it *before* the machine sleeps, so the first frame after wake is already the lock screen. This is how P5's 1 second is reachable.
  - **Ordering** (from the desktop work). The compositor holds a logind delay inhibitor until the lock frame's page flip has *completed*, not only until the frame is drawn, because the session may be frozen straight afterwards. Where the session freeze is turned off for Nvidia (section 2.5), the compositor keeps running while the machine goes to sleep, so it must stop scheduling frames itself once it releases the inhibitor.
- **Display power.** Dim, then turn the display off after the idle delay; the display off means the compositor schedules no frames at all.
- **Panel self-refresh** lets the panel keep showing the last frame while the GPU and display link sleep. On Linux it exists for Intel (PSR, Panel Replay) and AMD (Panel Replay), but flicker bugs lead the kernel and users to turn it off on some panels: AMD turned Panel Replay off by default on several display versions in 2024 ([kernel commit](https://github.molgen.mpg.de/mariux64/linux/commit/d17846a096b3127e6b3d4164874385cbc39367c4.patch)), and the Framework 13 Pro flickers with it on ([forum](https://community.frame.work/t/workaround-framework-13-pro-intel-core-ultra-series-3-screen-tearing-flicker-on-arch/83703)). The compositor's part is not to defeat it: no needless frames, a hardware cursor plane. Enabling it per machine is a quirk decided by measurement.
- **AMD backlight power saving** (ABM): a kernel setting since 6.9 that trades colour accuracy for power, set by power-profile daemons on battery ([kernel list](https://lkml.iu.edu/hypermail/linux/kernel/2402.2/00887.html)); it shows odd colours on OLED panels ([AMD issue](https://gitlab.freedesktop.org/drm/amd/-/issues/3359)). Our power service sets it per machine.
- **Variable refresh:** lowering the refresh rate when nothing moves may save power on panels that support it. Not researched; to measure.
- **GPU power:** the compositor must not keep a discrete GPU awake. On laptops with Nvidia, Nvidia's runtime power-off ([RTD3](https://download.nvidia.com/XFree86/Linux-x86_64/595.84/README/dynamicpowermanagement.html)) works only if nothing holds the GPU open; the compositor renders on the integrated GPU and opens the discrete one only for an output wired to it or an app that asks.
- **Agent desktops** ([02](02-desktop-environment.md) section 5) render only while someone watches or an agent acts; they are frozen with their agents at sleep.
  - **On battery,** a software-rendered agent desktop uses the plain CPU renderer (pixman). Measured in the desktop proof at 1080p, scrolling a terminal: about 6% of a core with pixman, about 265% with llvmpipe ([02](02-desktop-environment.md) section 10). Whether an agent desktop may wake a discrete GPU at all is tied to the rule above and is open (Q64).
- **Power profiles.** Distributions use power-profiles-daemon or tuned with a compatible interface ([Fedora change](https://fedoraproject.org/wiki/Changes/TunedAsTheDefaultPowerProfileManagementDaemon)); AMD's processor driver switches its energy preference on battery ([amd-pstate](https://docs.kernel.org/admin-guide/pm/amd-pstate.html)). Neither daemon is in freedesktop-sdk 26.08.6 (since 2026-12-24 we build power-profiles-daemon ourselves, for the battery menu: T899, [os/docs/power-modes.md](../os/docs/power-modes.md)); upower and gamemode are (checked in the pinned source, 2026-12-12, [24](24-performance.md) section 2). One sched-ext scheduler we may try, scx_lavd, reads the power profile through that interface, so our power service would have to provide it or drive the scheduler itself. Our power service could own profiles itself.
- **App frameworks** (measured in the desktop proofs, [02](02-desktop-environment.md) section 10.9): every UI framework candidate idles at 0% CPU, but the Rust candidates wake about twice a second at idle (cause not investigated), Blitz repaints the whole window for any change, and the Bun runtime wakes 100 to 150 times a second. These bear on promise P8 (idle battery life) and on the framework choice (Q4).
- **Where the compositor proof stands against this list** (02 section 10.9): no "preparing for sleep" hook yet, so no lock before sleep; the pointer is drawn in the scene, not on a hardware cursor plane, so moving it redraws the screen; the display is never powered off; only one GPU was tested.

## 6. How we measure

### 6.1 The rig

One per qualified machine. Practical for a small team; nothing in it needs a lab.

- **A controller:** any small always-on Linux machine on the same network, which drives tests over SSH and keeps results. It does not depend on the machine under test surviving.
- **Mains control:** a network-controlled smart plug on the charger, to test on battery, on mains, and the transitions.
- **Power measurement:** a logging USB-C power meter between charger and laptop for awake and charging measurements; for sleep drain, the battery's own counters over long runs (below). A bench supply in place of the battery would be more exact but means opening the machine; not proposed at first.
- **Lid:** most cycles use a timer to wake and our power service's sleep call, which runs the same path as the lid. A subset must use the real lid, because the lid path goes through the embedded controller. A small servo or an electromagnet near the lid's magnet sensor can do that; to be tried. Whether the lid state can be simulated in software is unverified and probably not.
- **Logs off the machine:** the kernel log sent over the network as it is written (netconsole) and the kernel's crash store (pstore), so a hang leaves evidence.
- **Hard reset:** a watchdog, or the smart plug plus a power-button actuator, for hangs.

### 6.2 What the kernel tells us on every sleep

All read on 2026-12-11 in kernel sources or documentation:

- `/sys/power/suspend_stats/`: success and failure counts, the last failing device and step, and **`last_hw_sleep`**, the time the hardware actually spent in its deepest state in the last sleep. If it is far below the time asleep, something blocked it; zero means the deepest state was never reached. This is P2's measure ([sysfs-power](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-power)).
- `/sys/power/pm_wakeup_irq`: what woke the machine.
- `pm_debug_messages` and `pm_print_times`: per-device timings in the log, for wake latency.
- **Intel:** `/sys/kernel/debug/pmc_core/` names which on-chip blocks and which device latency requests prevented S0ix ([pmc core.c](https://raw.githubusercontent.com/torvalds/linux/master/drivers/platform/x86/intel/pmc/core.c)).
- **AMD:** `/sys/kernel/debug/amd_pmc/` gives time to enter, time in, and time to leave the deepest state, and which blocks were active ([amd pmc.c](https://raw.githubusercontent.com/torvalds/linux/master/drivers/platform/x86/amd/pmc/pmc.c)).
- **Battery:** `/sys/class/power_supply/BAT*/energy_now` before and after a long sleep gives drain ([sysfs-class-power](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-class-power)). Battery gauges are coarse and some report stale values, so drain is measured over 8 hours, not minutes, and repeated.

**Under lockdown,** debugfs (where the Intel and AMD files live) is restricted **(the exact rule recalled: read-only files allowed; unverified for these files)**. The sysfs files above are unaffected. If debugfs is unreadable, triage runs on the debug image (D107) and the product image reports only the sysfs figures.

**Tools to reuse:** Intel's `sleepgraph` (in the kernel tree, `tools/power/pm-graph`) draws a timeline of every device's suspend and resume and runs multi-cycle stress tests ([pm-graph](https://github.com/intel/pm-graph)); AMD's `amd-s2idle` runs cycles and writes a report naming the cause of a failure ([amd-debug-tools](https://github.com/superm1/amd-debug-tools)); Intel's `S0ixSelftestTool` checks the S0ix path ([Intel](https://github.com/intel/S0ixSelftestTool)); ChromeOS's `suspend_stress_test` defines failure the way we want: a cycle fails if the success count did not rise, the deepest-state counter did not rise, or new errors appeared ([source](https://chromium.googlesource.com/chromiumos/platform2/+/master/power_manager/tools/suspend_stress_test)).

**Built into the OS, not only the rig.** Our power service records, for every sleep, its length, hardware-sleep residency, wake reason and battery used, and keeps the last few weeks locally. The shell can then say "Last night your computer used 9% while asleep; the network card kept it awake", which is SleepStudy done well. This also gives us field data from every machine, with the user's consent (how it is sent is a later question).

**Battery history (built, T1537).** The level and charging samples that UPower keeps for seven days survive a restart ([04](04-state-model.md) section 3.6). They do not say when the computer slept: what a sleep used needs a record of its own, proposed with the mark of D166 (T090).

### 6.3 Wake latency

- Lid open to the lock screen lit: the compositor logs the presentation time of its first frame after resume; the kernel logs the resume start. P5's figure is the difference.
- Wi-Fi, Bluetooth, audio, displays, fingerprint: each subsystem's "ready" event logged by our power service with timestamps, collected per cycle.

### 6.4 The per-release gate

For every qualified machine, before a release ships:

1. 200 sleep cycles, mixed lengths (10 s to 10 min), on battery and on mains, 20 of them with the real lid: P1, P2, P10 must pass on every cycle.
2. One 8-hour sleep on battery from about 80%: P3.
3. Wake latency over the 200 cycles: P5, at the 95th percentile.
4. One battery-to-empty run while asleep, monthly rather than per release: P6, P7.
5. Awake idle and light-use battery runs, per major release: P8, P9.
6. A 2,000-cycle soak monthly.

A failure blocks the release for that machine. Results are published with the release.

### 6.5 What a virtual machine can test

Almost nothing about power. QEMU can suspend a guest and wake it ([QMP reference](https://www.qemu.org/docs/master/interop/qemu-qmp-ref.html), `system_wakeup`), so a VM can test **the software path**: programs frozen and thawed, logind and our power service, inhibitors and the agent keep-awake rules, the lock-before-sleep frame, harness resume after sleep, snapshot at sleep entry, and the boot after a simulated flat battery. It cannot test drain, deepest-state residency, firmware, the embedded controller, the lid, real drivers or wake latency. s2idle in guests has had wake problems historically ([Red Hat bug, 2015](https://bugzilla.redhat.com/show_bug.cgi?id=1223541)); current behaviour unverified.

## 7. A hardware qualification policy

**Recommendation: yes, publish which machines sleep is certified on.** Under D119 the alternative, "sleep works on many machines", is the Linux status quo the owner is reacting against. Apple controls its hardware; ChromeOS qualifies every model; Ubuntu certifies machines with a 30-cycle sleep test ([Ubuntu](https://certification.canonical.com/docs/programmes/desktop/Desktop_Coverage_Guide_26.04/)). Our bar is higher than Ubuntu's because the promises include drain and latency.

**Three tiers:**

| Tier | Meaning | What the OS does |
| --- | --- | --- |
| **Certified** | Passes the gate (section 6.4) on every release; in our rig, or a trusted tester's identical rig | Full promises. Known quirks applied automatically. |
| **Works, not certified** | Community reports good; no rig | Sleeps; Settings says sleep is not certified on this model and shows the sleep reports of section 6.2 |
| **Sleep unreliable** | Known not to meet the promises (today: Apple M3 and later) | Says so at install and in Settings. Lid close turns the display off and locks; whether it also sleeps, powers off or hibernates is decided per model. |

**What certifying a machine requires:**

- the machine (a specific model and board, with the SSD and Wi-Fi card it ships with) in a rig;
- a known-good firmware version, and a warning in Settings if the machine runs an older one;
- its quirks recorded as data in the image, matched by the machine's identity;
- someone who owns it: triages failures, reports firmware bugs to the vendor, and keeps the rig running;
- a re-test whenever the kernel, firmware, Nvidia driver or power service changes, which in practice means every release.

**Cost.** Each certified machine is a rig and a share of someone's time, indefinitely. Two or three laptops at first is realistic.

## 8. First steps

In order. Items 1 to 4 need no hardware.

1. **Audit the kernel configuration for laptops** (kernel work, no hardware). Check the options listed in section 3 in our kernel element, and that the sleep debugging interfaces are built in and readable under lockdown. Output: a list of changes to our kernel configuration.
2. **Write the power service's design** (spec work). Its interface to the shell and the agent manager, its ownership of the lid inhibitor, the low-battery dark wake (P6), wake-source configuration, the per-sleep record, quirk data. Decide whether to keep systemd's user-session freeze (it conflicts with Nvidia, section 2.5) or freeze only our own slices.
3. **Software-path tests in a VM** (build work, runs in CI). Sleep and wake cycles in QEMU checking the items of section 6.5. These become part of the image tests in [08](08-base-build.md).
4. **Design and order the rig** (owner's approval for purchases). Controller, smart plugs, a USB-C power meter, a lid actuator to try.
5. **Framework 13 baseline, before our image** (hardware in hand; owner's time to install Windows once). Measure P1 to P9 under Windows, then under a current stock Linux distribution, on the same board and firmware. Windows gives P8's reference and tells us what the hardware can do; the Linux distribution tells us where Linux stands before we change anything. About a week of rig time.
6. **Our image on the Framework 13** (hardware, our kernel booting on it, which depends on Secure Boot enrollment on real firmware, untested, [08](08-base-build.md)). Run the gate; find every blocker with the tools of section 6.2; fix what is ours, record quirks, report the rest upstream.
7. **The Alienware desktop with Nvidia** (hardware; D13's Nvidia modules built and signed). The desktop promises; the Nvidia sleep path with our freeze policy.
8. **Macs:** follow Asahi's progress; test the Mac mini when display-controller support for its chip exists. Pass this spec's section 4.3 to the agents working on Mac compatibility.
9. **Write the per-release gate into the release process** once item 6 passes once.

## 9. Questions for the owner

1. **The promises and their numbers (section 1).** Accept P1 to P10 as targets, to be revised after the first measurements? *Recommendation: yes. They are anchored on Microsoft's and ChromeOS's own targets; the Framework 13 under Linux today misses P3 by 2 to 15 times, so P3 is the hard one.*
2. **Hibernation (section 5.1).** Keep it off in v1, protect against a flat battery with a safe power-off from sleep, and adopt hibernation when an upstream encrypted-hibernation series merges? *Recommendation: yes. Carrying an unmerged series would put unreviewed cryptographic code in the chain that D102 relies on.* **Overtaken (D165):** hibernation is needed; the question as it stands now is in section 5.1.
3. **Key in memory during sleep (section 5.2).** Keep each user's folder key in memory during ordinary sleep, as macOS, Windows and ChromeOS do, with a per-user "secure sleep" option later? *Recommendation: yes. Locking at sleep makes instant wake and fingerprint unlock impossible under D120.*
4. **Agents and a closed lid (section 5.3).** Lid closed always sleeps, except on mains when the user has explicitly asked agents to keep running; unplugging ends it within 5 seconds? *Recommendation: yes (option B).*
5. **The Macs (section 4.3). Decided (D130): the Framework 13 is the sleep reference for now; sleep on the MacBook Air M5 is looked into by a separate agent, outside this plan for now.** The question as asked: Under Linux today, sleep does not work on M3 and M4/M5 are not supported at all. Should the MacBook Air M5 stay a first machine for laptop sleep, or should the Framework 13 be the sleep reference, with Macs marked "sleep unreliable" until upstream changes? *Recommendation: Framework 13 is the reference; Macs stay first hardware for everything else, honestly marked for sleep. This is a conflict between D117 and D119 that only the owner can settle.*
6. **Which Framework 13 board. Decided (D130): the Intel Core Ultra X7 358H**, so the Intel tools of section 6.2 apply, not AMD's. The question as asked: If not yet bought: *recommendation, leaning AMD Ryzen AI 300,* because AMD's kernel engineers maintain the s2idle debugging guide and tools we would use; with the caveat that its stock MediaTek Wi-Fi card has resume problems in recent reports, so budget for swapping the card. The Intel Core Ultra Series 3 board is the newer alternative with Ubuntu certification, but has fewer months of reports. If a board is already owned, start with it.
7. **Kernel patches for power.** May we carry patches in our own kernel element (quirks, fixes not yet merged), given the maintenance cost on every kernel bump? *Recommendation: yes for small hardware fixes that are on their way upstream, each with an upstream link and an end date; no for anything in the security chain (such as hibernation) until upstream accepts it.*
8. **Qualification (section 7).** Publish a certified list in three tiers, and buy the rigs for it? *Recommendation: yes; start with the Framework 13 and the Alienware desktop.*
9. **Rig purchases and the owner's time.** Approve buying a rig (a few hundred dollars per machine, **estimate**) and one Windows installation on the Framework for the baseline? *Recommendation: yes; without a Windows baseline, P8 has no reference.*

## 10. Not verified

- Anything measured on our image: nothing is.
- Every drain figure for Framework machines comes from user forums; none from Framework itself.
- Whether Nvidia's 615 branch makes kernel suspend notifiers the default (reported, not in Nvidia's README).
- The current state of panel self-refresh defaults in 2026 kernels, Intel and AMD.
- macOS sleep internals on Apple Silicon, and any Apple drain figure.
- ChromeOS hardware qualification requirements for standby (not public) and whether its hibernation ever shipped widely.
- systemd timers' `WakeSystem=` default; the desktop portal's inhibit flags; whether debugfs power files are readable under our lockdown; cryptsetup's key-derivation time for homed's keyslots.
- Whether freedesktop-sdk ships fprintd or the sleep tools named here. (power-profiles-daemon and tuned: it ships neither, checked 2026-12-12.)
- Whether Framework publishes all firmware through LVFS; whether its EC firmware is open.
- Whether the lid state can be simulated in software; how vendor labs automate the lid.
- Alienware Aurora sleep states and behaviour beyond three user reports.
- Memory encryption and DMA protection on each first machine.

## 11. Evidence for a stuck suspend or resume

Built on 2026-12-16 on the work branch `base/sleep-evidence`, after the lab desktop hung once in 43 sleep cycles and left nothing to read (Q140). Built for the TEST image first, except the kernel configuration, which both images share. **Since D157 (owner, 2026-12-16) the product image does the same after a kernel stop:** on the branch `base/startup-2`, the restart 10 s after a panic, the crash-log collector and its pstore settings moved into the product image (`rouge/crash-logs.bst`, listed by `rouge/system.bst`). What stays in the TEST image only: the journal on disk (11.5; where the product's logs live is not decided, spec 04 section 4.3) and the hang test module (11.7).

### 11.1 What happened before

- The kernel had no suspend watchdog (`CONFIG_DPM_WATCHDOG` off). A driver whose suspend or resume callback never returns leaves the machine powered, with devices off, answering nothing, for ever.
- A kernel panic stopped the machine for ever: `CONFIG_PANIC_TIMEOUT=0` and no `panic=` on the signed command line.
- pstore was built (`CONFIG_PSTORE`, `CONFIG_EFI_VARS_PSTORE`, compression on) with UEFI variables as its store on PCs (`efi_pstore`, which is what the lab desktop reports). It records the end of the kernel log on a panic or an oops, about 10 KiB in 1 KiB variables. But at the next boot `systemd-pstore`, where enabled, moves the records into `/var/lib/systemd/pstore`, which is in memory on our image, and erases them: they were gone at the following restart.
- The journal is in memory (spec 04 section 4.3).

### 11.2 The kernel (both images, x86_64)

Read in Linux 7.3.8 (`drivers/base/power/main.c`, `kernel/power/Kconfig`, `fs/pstore/platform.c`, `drivers/firmware/efi/efi-pstore.c`, `kernel/printk/printk.c`):

- **The watchdog.** `CONFIG_DPM_WATCHDOG=y`, on by default. One timer per device callback, in the main suspend and resume phases only (`device_suspend()` and `device_resume()`); the late, early and no-IRQ phases, and the platform's own sleep and wake, are not covered. In 7.3 it has two stages: after the warning timeout it logs the stuck task's stack and carries on; after the timeout it logs the device and the stack at emergency level and panics with "*driver* *device*: unrecoverable failure".
- **Timeouts.** Upstream default: 120 s for both, so no warning. Chosen: **warning after 10 s, panic after 60 s.** The slowest healthy device on the lab desktop takes 1.3 s (nouveau); 10 s flags anything eight times slower with a stack trace, harmlessly. 60 s leaves room for slow but working devices that are not measured yet (a spinning disk's spin-up, Nvidia's own driver saving video memory, a Thunderbolt dock), and is short enough that the machine restarts (11.3) within about 70 s, before most people would pull the plug, which would lose the record. Both can be lowered at run time (`kernel.dpm_watchdog_timeout_secs`, `kernel.dpm_watchdog_warning_timeout_secs`) and the watchdog switched off (`pm.dpm_watchdog_enabled`); the configured 60 s is also the most the timeout can be raised to without a kernel rebuild. The watchdog is an ordinary kernel timer, and the timer wheel lets a timer this long fire late by up to about 4 s (`kernel/time/timer.c`, at 1000 Hz), so the panic comes 60 to about 65 s after the callback started (63.6 s in the VM).
- **EXPERT.** The watchdog depends on `CONFIG_EXPERT`, which changes some defaults when turned on. The kernel element puts back every value it changed, checked by comparing the whole configuration before and after: the only differences left are EXPERT, the four watchdog symbols, and two symbols that only make menus visible (`ARCH_HAS_ZONE_DMA_SET`, `MEDIA_HIDE_ANCILLARY_SUBDRV`). This has to be checked again at each kernel bump.
- **x86_64 only.** freedesktop-sdk's aarch64 configuration has no `CONFIG_PM_DEBUG`, which the watchdog needs; turning it on there is a separate change, for when sleep on aarch64 is worked on.
- **Left as they were, on purpose:**
  - `CONFIG_PANIC_TIMEOUT=0`: whether a panic restarts the machine is set on the command line per image (11.3).
  - Panic on oops, the hung-task and soft- and hard-lockup detectors: off. An oops is already saved by pstore (its dump threshold is "oops" unless `printk.always_kmsg_dump` is set). Panic on oops would turn every harmless driver oops at boot into a restart loop on the lab machine; the hard-lockup detector wakes every CPU periodically, which costs idle power (P8, P9).
  - `CONFIG_PSTORE_CONSOLE`, `CONFIG_PSTORE_PMSG`, `CONFIG_PSTORE_FTRACE`, `CONFIG_PSTORE_RAM` (ramoops): off. UEFI variables only take panic and oops dumps (`PSTORE_FLAGS_DMESG`); the others need a RAM store, which a power cut erases (11.5).
  - `pstore.kmsg_bytes` at its default, 10,240 bytes of compressed records, about 30 KiB of log: the stuck device's messages, both stacks and the panic fit, and it writes about ten UEFI variables per crash. More would spend more of the firmware's small variable store, whose filling has broken firmware in the past.
  - ACPI ERST: built with `CONFIG_ACPI_APEI`; pstore uses whichever store registers first, and on the lab desktop that is `efi_pstore`.
  - Nothing is needed for a panic during suspend to reach pstore with the consoles already suspended: the dump reads the kernel's log buffer directly (`kmsg_dump`), not the consoles. The panic does not appear on the screen or a serial console, which are suspended; `no_console_suspend` would show it, but can itself hang real hardware, so it is not set.
  - `CONFIG_PM_TRACE_RTC` was already on (11.5).

### 11.3 After the panic (both images since D157)

1. A device's suspend or resume callback has not returned for 10 s: the kernel logs a warning with the stuck task's stack.
2. At 60 s: the kernel logs "**** DPM device timeout ****" for that device with its stack, and panics naming it.
3. pstore writes the end of the kernel log to UEFI variables.
4. `panic=10` (on the signed command line of both images, `kargs.d/70-rouge-panic.toml` from `rouge/crash-logs.bst`; until D157 the TEST image's only, as `70-rouge-test-panic.toml`): 10 s later the machine restarts by itself. Nothing is needed from outside. On the lab desktop this is not tested yet: the restart should bring back the screen, network and USB with the new boot.
5. At the next boot the records appear under `/sys/fs/pstore`. `systemd-pstore`, if enabled, only copies them into the journal (`pstore.conf.d/50-rouge.conf`: `Storage=journal`, `Unlink=no`).
6. Once the machine area is open, `rouge-crash-logs.service` copies them into the machine area (11.4), writes them to disk, and only then deletes them from pstore, which deletes the UEFI variables.

**The trade-off, plainly.** With a restart on panic, a stuck resume costs the user their session: everything unsaved is lost, and the machine starts again at the sign-in screen. Without it, the machine stays dead, screen off, until someone pulls the power, which also loses the session; the panic's record is kept either way. A device that would have recovered after more than 60 s now ends in a panic instead.

### 11.4 Where crash logs live

**Built for both images** (TEST first; the product image since D157, branch `base/startup-2`):

- **Place:** the machine area (spec 04 section 3.6, D110), directory `crash/`, at `/var/lib/rouge/area/crash/<UTC time>-<boot id>/`, one directory per boot that found records: the raw records, `log.txt` (the parts joined, oldest first) and `meta` (when, by which image with its version and which kernel, the panic or oops line, and the suspend watchdog's line, which names the device).
- **Why there:** it is on disk and survives restarts; it is encrypted, and kernel logs can hold network names, addresses, device serial numbers and file names; it opens at boot without anyone signing in. The users' folders are wrong for it: the machine's crash belongs to no user.
- **Who can read it:** root only (the area is root-only; `crash/` is mode 0700). Later, the error-reporting service and an administrator's view in Settings, through our own interface; never apps or agents.
- **Size and pruning:** each crash is about 10 to 40 KiB. Kept: the newest 20 directories and at most 4 MiB in all, pruned at each collection, oldest first. The area is 128 MiB.
- **The UEFI store is emptied after copying,** and only after the copy is on disk. If the area cannot be opened (the TPM refused), the records stay in UEFI variables until a boot that can open it.
- **For error reporting (D138):** each directory is one report: `meta` says what and when, `log.txt` is the evidence. Sending is not built and needs the owner's choices on consent (Q129).

### 11.5 A log of the previous boot, without a panic

The question after the lab hang was "where was it stuck?", and a panic needs the watchdog to fire, which it does not for a hang outside a device's main callback. The cheap options, for a machine whose power is cut at the plug:

| Option | Survives a power cut? | What it shows |
| --- | --- | --- |
| **The journal on disk (TEST image, built)** | Yes, up to the last write | Everything until programs are frozen at the start of sleep; nothing after (journald is frozen too). It tells "hung during sleep" from "hung before or after", not which device. |
| pstore console or ramoops in RAM | **No.** RAM loses its content when the power goes. It might survive a warm reset, on hardware whose firmware does not clear memory, which is not this case. | The kernel's console log up to the hang |
| `printk.always_kmsg_dump` | No: it adds dumps at clean shutdown, reboot and halt, none of which happens in a hang | — |
| `pm_trace` (`CONFIG_PM_TRACE_RTC`, already built) | Yes: it keeps a hash of the last device to start resuming in the battery-backed clock | Names the device stuck in **resume** only, at the next boot ("hash matches"). It overwrites the clock's time, so the clock is wrong after every resume, and it cannot run together with clock-alarm cycles. A one-off diagnostic, not for the soak. |

**Built:** the TEST image keeps its journal on the machine's subvolume (`/var/lib/rouge/machine/test-journal`, bound at `/var/log/journal` before journald moves its log there; 256 MiB at most; written at least every 15 s), and the soak tool forces a write (`journalctl --sync`) before each sleep. After a hang and a power cut, `journalctl -b -1` shows the previous boot up to the start of sleep. **Nothing cheap survives a power cut and names a device stuck outside the watchdog's reach**; for that, pm_trace (resume only) or the network console are the next steps, by hand.

### 11.6 Tests in a VM

Integrity tests SL1 to SL3 (`os/tests/integrity.py`; named S1 to S3 on the work branch, renamed at the merge because S1 is the start-up test), on the sealed TEST image under Secure Boot with lockdown and signed modules, in GitHub Actions, on every build. QEMU offers suspend-to-idle only here (S3 is turned off in the VM, as on the lab desktop). The clock alarm does not end suspend-to-idle under QEMU (it raises the RTC's ACPI wake event only when the VM is in a firmware sleep state, which suspend-to-idle is not), so the sleep tests are woken by a key on the serial port, made a wake source; on the lab desktop the clock alarm works. The TEST image carries a small test-only module (`os/files/kernel/test-sleep-hang`, not in the product image) whose device's suspend or resume never returns when asked.

| Test | What it does | Result (integrity run 49737721790, image from base run 49700537710) |
| --- | --- | --- |
| SL1 | Three suspend-to-idle cycles with the watchdog on | Pass: `suspend_stats success/fail before: 0 0; after: 3 0`; no watchdog message; each cycle ended by a key on the serial port (40 s, see above) |
| SL2 | Loads the test module with its suspend stuck, asks for sleep, touches nothing | Pass: callback entered at 16.55 s, warning at 10.04 s, panic at 62.77 s (configured 60 s); new kernel 78.3 s after the sleep request; `/var/lib/rouge/area/crash/<id>/` holds 15 records, `log.txt` and `meta` with `dpm_watchdog=... rouge-test-sleep-hang rouge-test-sleep-hang: PM: **** DPM device timeout ****`; pstore empty; still there, alone, after one more restart |
| SL3 | Watchdog off, resume stuck, power cut after 90 s, cold start | Pass: no restart by itself; after the cut `journalctl -b -1` ends with the marker written before sleeping; pstore empty, as expected without a panic |

E1 (what survives a restart) also passes with the TEST image's journal on the machine subvolume. The kernel, repro (x86_64, two builds, bit-identical) and base workflows pass on the branch.

**What the VM shows:** the watchdog is built and on; it fires within its timeout for a device stuck in its suspend callback and names it; the panic reaches the UEFI variable store with the consoles suspended, under Secure Boot and lockdown; the machine restarts by itself; the log is kept in the machine area across restarts and the UEFI store is emptied; sleep and wake still work with the watchdog on; the journal of a hung boot survives a power cut.

**What it does not show about hardware:** that a real hang is a device stuck in a main-phase callback at all (the lab hang may be in a no-IRQ phase, in firmware, or in the platform's idle loop, where nothing here fires); that the desktop's firmware accepts UEFI variable writes from a panic, has room for them, and keeps them across a restart (OVMF does); timings of real devices against the 10 s and 60 s limits; S3; Nvidia's driver.

### 11.7 The soak tool

`lab/sleep-soak.sh [-n CYCLES] [-s SECONDS] [-m MARGIN] [NAME]`, run from the Mac. Per cycle: wall time, low-power residency gained, suspend statistics, the plug's readings while asleep, kernel warnings and errors. It stops at the first cycle that does not come back within SECONDS + MARGIN, records the plug's power and ping for a minute, and does nothing to recover the machine. Results: `build/lab/results/sleep-NAME-TIME.txt`. Written, not run yet.

### 11.8 `spd5118`

Seen on the lab desktop: on every resume, `spd5118_resume` returns -6 (`-ENXIO`) and the DDR5 modules' temperature sensors stop updating; sleep itself is not affected. Read in Linux 7.3.8 (`drivers/hwmon/spd5118.c`, `drivers/i2c/busses/i2c-i801.c`, `drivers/i2c/i2c-smbus.c`) and upstream's mailing lists:

- On resume the driver writes its saved registers back to the sensor (`regcache_sync`). The i801 SMBus controller answers -ENXIO when the target does not acknowledge.
- The likely cause: the firmware has set the chipset's **SPD Write Disable** bit, which blocks writes to addresses 0x50 to 0x57, where the sensors live. In 7.3 the i801 driver logs "SPD Write Disable is set" but registers the memory modules with `i2c_register_spd_write_enable()` regardless; the SMBus core already has `i2c_register_spd_write_disable()`, which skips DDR5 sensors, and i801 does not use it. The sensor driver then cannot write on resume. This is a known upstream problem (reports from 2025 on several Intel desktops); the hwmon maintainer's view (January 2026) is that the i801 driver must tell the sensor code that the range is write-protected, and that the driver "is simply not usable in this scenario". Patches exist (i801: do not instantiate spd5118 under SPD Write Disable, 2025, carried by Ubuntu; a 2026 series exposing the bit as an adapter quirk and making the sensor's resume tolerate it) but none is merged as of 7.3.
- Not confirmed on the lab desktop: whether "SPD Write Disable is set" is in its boot log. The soak tool records it in its header.

**Proposals (nothing built):** (a) carry the small i801 patch (call `i2c_register_spd_write_disable()` when the bit is set: a few lines, as in the 2025 patch) until upstream merges a fix: the sensors disappear on such machines, which is what upstream intends; (b) block the `spd5118` module in the image: loses the memory temperature everywhere, including machines where it works; (c) leave it: a harmless error each resume, and a stale sensor. *Recommendation: (a), once the soak confirms the bit is set; otherwise (c) until it is understood.* `CONFIG_SENSORS_SPD5118_DETECT` is already off; the sensors come from i801's own SPD registration, so no one-line configuration change fixes it without losing the driver.

### 11.9 For the owner

*Items 1 and 3 were answered by D157 (owner, 2026-12-16): (a), restart with the crash log kept in the machine area; telling the user at the next start is still to build.*

1. **The product image after a stuck suspend or resume.** (a) Restart 10 s after a panic, as the TEST image does, losing the session; (b) stay stopped on the panic, as today, until the power is pulled. In both, the crash log is kept. *Recommendation: (a), with the crash log kept in the machine area, and the next boot telling the user plainly that the computer restarted because a device did not wake, as macOS and Windows do. A dead machine that needs its power pulled is the worse failure for P10, and the session is lost in both cases.* The cost of (a): any panic restarts the machine, not only the watchdog's.
2. **The watchdog in the product kernel.** Built on, 60 s. Alternative: on, but only warning. *Recommendation: on, as built.*
3. **Crash logs in the machine area for the product image (11.4),** and the state-model edits that go with it.

## 12. Measured on the lab desktop (December 2026)

The machine of section 4.2 now exists: an Alienware Aurora ACT1250 with an RTX 5080, in the test lab. What follows was measured on it on 2026-12-15 and 16, on `main`'s lab image, with the fallback graphics driver (nouveau). Power is read at a smart plug, so every figure is for the whole machine at the wall.

### 12.1 What was measured

- **Only s2idle.** The firmware offers no S3, which settles the "recalled, unverified" line in section 4.2 for this model.
- **78 real sleeps, 76 clean, 2 hangs.**
- **Asleep:** 7.1 to 8.1 W, against 38 to 40 W idle. The platform was in its deepest idle state for nearly the whole sleep (820 of 824 s in the longest one).
- **Time:** about 4 s per cycle going to sleep and waking. Devices suspend in 1.3 s, of which nouveau takes 1.1 to 1.3 s; resume takes about 2.3 s. The machine is back on the network 14 to 15 s after a wake.
- **Wake by a key press** (through the KVM's USB keyboard): works.
- **Wake by a network packet:** works, 4 of 4, with USB wake off.
- **One driver fails to resume every time:** `spd5118` (section 11.8). Harmless, fixed in kernel 7.4.

### 12.2 The two hangs

Both looked the same: the machine sat at 35 to 38 W with no video and no network, and answered neither its clock alarm, nor a key press, nor a wake packet. A power cut at the plug brought it back both times. Nothing was left to read, which is why section 11 was built.

- **Not reproduced on purpose:** not by the stage-by-stage rehearsal (`pm_test`), not by sleeping again 20 s after a wake, not by key presses sent while the machine goes to sleep (14 of 14 clean).
- **A test that says less than it seems:** 14 clean cycles with `pm_trace` on. With it the kernel suspends devices one after another, so the timing differs from a normal sleep.
- **The orchestrator's inference, not shown:** 35 to 38 W is between the 7.5 W of sleep and the 40 W of idle, so the stop is inside a device's suspend or resume with the graphics card still powered. That points at nouveau. Desk research agrees at roughly even odds: kernel 7.3.8 is the first 7.3 release carrying a backported nouveau memory-mapping change, and three fixes to that area reached mainline on 2026-12-16 and are in no 7.3 release yet.
- **Two hangs in 78 is far from P10.** This machine does not pass the gate of section 6.4 as it stands.

### 12.3 What it means for the design

**Rules 1 to 3 are decided (D166, owner, 2026-12-17: "Yes, all three"); building them is board task T090.** The text below is as proposed; where it says "proposed", read "decided" for rules 1 to 3. Rule 2's time limit and exceptions, and how a user changes rule 1's list, are still to be chosen.

1. **Which devices may wake the machine is a policy, not a default.** A one-hour sleep ended after 14 minutes because the KVM's USB device woke the machine with no key sent. A device with the right to wake can use it at any time. Proposed: the OS decides the list per machine profile (keyboard, power button, lid, and the network card only where the user asked for it), and switches every other wake right off, as section 2.4 says.
2. **A wake that nobody follows up goes back to sleep.** After that wake the machine stayed awake at about 39 W, since nothing put it back to sleep. Proposed: a wake with no input within a short time returns to sleep. This is P5's other half. macOS goes back to sleep after a wake for the network or for maintenance ("dark wake") **(recalled, unverified)**. The time and the exceptions (a running agent, section 5.3) are to be chosen.
3. **A "suspend in progress" mark.** Written to disk before sleep and cleared after a successful wake. A start-up that finds the mark knows the machine never came back, even when the watchdog of section 11 could not fire (a hang outside a device's main callback, or in firmware). It costs one small synchronous write per sleep. It names no device, but it turns "the user thinks it crashed" into a counted event for error reporting (D138) and for the gate of section 6.4.
4. **Timed sleep tests in the lab switch the KVM's wake right off,** and the lab keeps tests short ([lab/README.md](../lab/README.md)): a rare hang is caught by evidence that is always on, not by long soaks.

### 12.4 The evidence chain on this machine (2026-12-16)

With the watchdog kernel of section 11 installed (`main`'s lab image, `25a40156`):

- **The kernel differs from the previous one only as intended.** Comparing the running kernel's configuration with the previous image's: added `EXPERT`, the four `DPM_WATCHDOG` options and `ARCH_HAS_ZONE_DMA_SET`; removed `MEDIA_HIDE_ANCILLARY_SUBDRV`, a menu-visibility option. Nothing else.
- **A stuck suspend, made on purpose** with the test module of section 11.6 (one device whose suspend never returns): the watchdog stopped the kernel 60 s after the device's suspend began, the machine restarted by itself, and was back on the network 105 s after the sleep request, with nobody touching it.
- **The record survived and names the device.** The kernel wrote 16 records to the firmware's variable store; at the next boot they were copied to the machine area (364 lines of kernel log), the summary names the panic and the device that timed out, and the firmware's store was emptied. The previous boot's journal was readable up to the sleep request. This settles the "not verified on hardware" items of section 11 for this machine: the firmware accepts the writes made during a panic, and the restart works.
- **Twelve normal sleeps after it: 12 of 12 came back,** 7.5 to 7.8 W asleep, with only the known `spd5118` error. Running total: 90 real sleeps, 2 unexplained hangs, both before this kernel.
- **What this does not show:** the two real hangs were not reproduced, so it is not shown that the watchdog would have caught them. In kernel 7.3 it covers each device's main suspend and resume step, not the late and early ones.

### 12.4a With Nvidia's own driver (2026-12-17)

All the sleeps above ran on the open-source `nouveau` driver, the main suspect for the two hangs. On 2026-12-17 the machine was switched for a few minutes to the lab image that loads Nvidia's driver (open kernel modules 620.85.02 built against our kernel, [28](28-hardware-profiles.md) section 10; an image from before the suspend watchdog) and `lab/sleep-soak.sh` was run once.

| | Result |
| --- | --- |
| Cycles | 12 of 12 came back (s2idle, 20 s each, ended by the clock alarm); `suspend_stats` 12 successes, 0 failures |
| Asleep | 7.3 to 7.8 W at the plug, the same as with `nouveau`; the platform's low-power counter gained the full 20 s each cycle |
| Awake, idle | 37.5 W at the plug, the card in its lowest state (P8, 14 W by `nvidia-smi`); about 40 W with `nouveau` |
| After each wake | About 78 W at the plug for several seconds before returning to idle. Not explained, and not compared with `nouveau`'s wake (the earlier runs did not sample it) |
| Kernel log | No Nvidia error and no Xid. The known `spd5118` resume error each cycle, and one Nvidia warning per wake about the HDMI monitor's pixel clock |

**What it shows and what it does not.** Sleep and resume work with Nvidia's driver on this machine. Twelve clean cycles do not show that the hangs are gone: at the rate seen with `nouveau` (2 in 90), twelve clean cycles would happen three times in four by chance. The comparison needs the Nvidia image with the watchdog kernel (after `base/nvidia` is merged) and many more cycles, taken a few minutes at a time.

**With the watchdog kernel, later the same day.** After `base/nvidia` was merged, the machine ran `main`'s lab image (commit 9c8c4aa): Nvidia's driver and the suspend watchdog kernel of section 11 together. `lab/sleep-soak.sh` was run ten times, five minutes each, while nobody else needed the machine.

| | Result |
| --- | --- |
| Cycles | 120 of 120 came back in one boot; `suspend_stats` 120 successes, 0 failures. With the 12 above: **132 of 132 on Nvidia's driver** |
| Asleep | 7.4 to 7.8 W at the plug in every batch |
| Evidence | No Nvidia error, no Xid, no watchdog warning, nothing in the crash store. The known `spd5118` resume error each cycle |

**What 132 clean sleeps show.** If hangs came at the rate seen with `nouveau` (2 in 90), 132 sleeps without one would happen about one time in twenty. So the hangs very probably belong to `nouveau` on this card, or are much rarer with Nvidia's driver. It is not proof that there are none: the rate of 2 in 90 is itself a rough figure, and a rate a few times lower would still pass this test more often than not. The conditions are also narrow: 20-second sleeps ended by the clock alarm, a text console, no desktop session and no app using the card.

**Going back.** The Nvidia image's older bootc refused to switch to the image the machine had just left ("same fs-verity digest as the existing rollback deployment"). `bootc rollback` and a restart from the OS brought the previous image back in under a minute.

### 12.5 Next

- The watchdog kernel stays on this machine, so that the next hang, if it is within the watchdog's reach, names a device.
- The three nouveau fixes, when a stable kernel release carries them.
- The same short tests with Nvidia's own driver, as a comparison. It has hang reports of its own on this card generation, so it is a test, not a fix.
- Not tested at all: a laptop, a lid, a battery, a desktop session running during sleep.

### 12.6 What is built

**Built on 2026-12-25** (board task T090): rules 1 and 3 of 12.3, in both images: element `rouge/sleep.bst`, files in `os/files/sleep/`. Rule 2, and idle sleep with it, are built on the system's side only (12.8): the desktop does not yet say when nobody is there, so a computer does not yet sleep by itself.

**The record (rule 3).**

- `rouge-sleep-record.service` is started by `sleep.target` and stopped when it goes. Before the sleep it writes a mark; after the wake it turns the mark into one line of the history. It is wanted and never required, and may hold a sleep back 2 s at most.
- `rouge-sleep-lost.service`, at each start, turns the mark of an earlier boot into a line that says the sleep never came back.
- The store is `services/sleep/` in the machine area (256 KiB, root only): when a computer was used is not written to the disk in the clear. With no area it is in memory: the history works for that start, and a lost sleep is not counted.
- Every program of the computer may read `/run/rouge/sleep/history`, the newest 100 lines. The file is not there before the first sleep.

```
v=1 from=1798290000 to=1798293600 end=woke level=81,79 energy_uwh=40100000,39200000 mains=0,0 by=i8042
v=1 from=1798300000 to= end=lost level=64, energy_uwh=31000000, mains=0, by=
```

`from`, `to`: seconds since 1970. `end`: `woke`, `failed` (the kernel refused the sleep) or `lost`; a battery that ran out asleep and a button held down also read as `lost`. Pairs are before,after: the level in percent and the energy of the computer's own batteries (empty where there is none, or the battery does not say), and whether it was on mains. `by`: the name of the interrupt that woke it, empty when the kernel does not know, and always on aarch64, whose kernel does not record it. A reader ignores a key it does not know.

**What may wake the computer (rule 1).**

- The kernel gives the right to wake to few devices by itself. `81-rouge-wake.rules` takes it from i2c touchpads and touchscreens, and decides it for each network card: a card has it when its `.link` file, or a drop-in of that file, asks with `WakeOnLan=`, and not otherwise. That is how a person, or an image, asks. The card's answer is worked out at every udev event, after systemd has set the card, because systemd leaves alone a card that is already set as asked, and some drivers start a card with the wake on.
- The rest keeps what the kernel set: keyboards, the power button, the lid and other buttons of the computer, the clock alarm, battery and mains events, USB controllers, PCI bridges and Thunderbolt. A Bluetooth keyboard does not wake the computer.
- `os/tools/wake-holders` prints what holds the right on a machine and what its list does not name.
- A hardware variant or profile adds a later-numbered udev rules file, or replaces this one by its name. The Mac's variant has one (`82-wake-rouge-apple.rules`, 2026-12-26): its Bluetooth part has no right to wake until each device can be decided by itself (T1585); the lid, the power button and the keyboard keep theirs. A person has no way to change the list yet.

**A limit.** The right belongs to a whole USB device. A receiver or a remote keyboard that is a keyboard and also a mouse keeps it, so its mouse, or a stray signal of it, can still wake the computer. The lab's remote keyboard is such a device: rule 1 does not stop the wake of 12.3, and rule 2 is what covers it.

**Cost,** in an aarch64 VM on an Apple Silicon Mac, 21 sleeps: before the sleep 42 ms in the middle, 65 ms at worst; after the wake 59 ms and 74 ms, which holds nothing back.

**Tested** in a VM in every build (integrity test SR1). Seen on the test PC on 2026-12-25, with the card's rule as first built: `wake-holders` finds nothing that its list does not name, a network card loses the right, one that a `.link` file asks for has it, and a short sleep leaves its line. Not shown on real hardware: that a key, the lid and the button still wake and nothing else does, touchpads, docks, and whether a battery's level read just after a wake is stale.

### 12.7 Fans that stop after a sleep (2026-12-26, task T1574)

On the lab desktop (an Alienware Aurora ACT1250, firmware 1.12.0, our kernel 7.4.0) every fan stopped after a sleep and stayed still until a restart. The fans ran on for some seconds after the wake, more slowly, and stood at 0 within a minute, so a reading taken sooner says nothing. Setting them by hand was accepted and did nothing. The processor then reached its heat limit under load, slowed to about a tenth of its speed, and after about 45 minutes the computer switched itself off. The earlier sleeps of this section did not read the fans.

**What the trials showed** (seven sleeps):

- It takes both the kernel's sleep calls to the firmware and a real deep sleep: the calls with no deep sleep (`pm_test=platform`) left the fans running, and so did deep sleep with no calls (`acpi_x86.sleep_no_lps0`).
- Once the fans have stopped, a sleep with no calls does not bring them back.
- The processor sleeps as deeply either way (87.6 and 88.5 of about 90 s).
- At the wall, asleep: 11.0 W with no calls, 6.0 W with them.

**Cause: likely, not proven.** On Intel computers the kernel sends Microsoft's sleep notifications with revision 1, and [Microsoft's page](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-firmware-notifications) gives revision 0; the same page names fans among what firmware stops at sleep entry and restores at exit. This firmware appears to tell its fan control of a sleep and of its end only for revision 0. Of the other calls, the one for deep entry lets the power supply drop its main outputs where a firmware setting allows it; that setting was not read. No change of ours was tried against the revision.

**What is done.** On the models listed in `os/files/hardware/alienware/rouge-sleep-alienware.service`, a unit sets `acpi_x86.sleep_no_lps0` at every start, before anything can ask for a sleep; x86_64 images only. A second model of this maker is one line there. Every other computer is as before. Test SR1 reads the switch on an ordinary virtual machine and on one that names itself a listed model.

**What it costs:** about 5 W more while asleep on this desktop, nearly twice. Whether lights stay on as when awake was not seen; a wake by a key or the power button was not tried with the switch.

**Open.** Which other computers are like this is not known, and nothing a program can read before the first failure was found. A check after each wake that says when the fans stand still while the computer is hot is proposed and not built.

### 12.8 Idle sleep, and the wake that nobody follows (D430)

**The guard orders every such sleep** (`rouge-idle-guard`). logind's own idle action is off (`IdleAction=ignore`) in every image. So where the guard is not running, nothing orders a sleep.

**When.** Once everything below has held for logind's `IdleActionSec` (2 minutes) without a break, and every session has said for as long that nobody is at it. Anything against it starts the 2 minutes again, and so do a wake, a new logind and a change of the desktop's wait. So an inhibitor that ends, or a console that closes, after hours does not put the computer to sleep at once. The clock is the monotonic one, which stands still in sleep.

**What has to hold:**

- There is a graphical session and no other kind. A **text console** and a **remote sign-in** are somebody there. So is **no session at all**. A session class or state that is not known is somebody too; a service manager or a cron job is nobody.
- logind says that every session is idle.
- No inhibitor of `idle` or `sleep` is held, a weak one too.
- No sleep is already being prepared.
- The time in force is not `never`, or nobody has been there since the last wake: **after a wake that nobody follows it sleeps again after 2 minutes, always** (D430).

**Nobody since the wake** ends as soon as somebody has been there: a console or a remote sign-in, or a hint that is false more than 30 s after the wake with no inhibitor to make it so. An inhibitor does not end it: a download after a wake that nobody followed is still nobody. A sleep that failed (the count of successful suspends stands) is no wake, and the waits between tries go on growing.

Anything that cannot be read, or an order that logind refuses: no sleep, and another look later, each time twice as long, to 5 minutes.

**Limits:**

- A guard that starts again within two minutes of a wake with `never` stays awake.
- Image times under 3 minutes are for tests only.
- Where the saved setting cannot be used, setting one time gives the other the image's.
- A key pressed in the same milliseconds as the order comes too late, as with logind's own idle action.

**Off:** `IdleActionSec=infinity` is no sleep of any kind, after a wake either; the desktop's file says 1680 whatever the times are.

**The desktop says "nobody there"** for a graphical session, with the session's idle hint (not built yet). It waits the time written in `/run/rouge/sleep/idle-after`: one line, seconds without input (the desktop also takes `never`, which the guard does not write); world-readable, replaced by rename, in a folder that is there from the start and never removed. At each wake it says "not idle" and at once "idle", so that with no input the computer sleeps again 2 minutes later, every time. A compositor that ends says nothing more: the session's unit takes its session's "idle" back.

**The times.**

- 600 s on battery and 1800 s plugged in; a computer with no battery is plugged in. The desktop's file holds the time less the 2 minutes, and 1680 where the time is `never`: the desktop still says after 28 minutes that nobody is there, which open apps wait for to be updated, and no sleep follows (T1818). The guard writes it again when a charger comes or goes.
- A setting is kept in `services/sleep/times` in the machine area. With no area there is no guard. A setting that is there and cannot be read, or makes no sense, is `never` on both.
- Plugged in may be `never`; on battery may not, until the owner says.

**The call** is `com.rougeos.Sleep`, Varlink on `/run/rouge-idle-guard/socket` (`os/services/idle-guard/com.rougeos.Sleep.varlink`).

- `GetTimes` and `Watch`, for anyone; both also say whether the caller may set.
- `SetTimes`, for an administrator: one time or both, each 180 to 86400 s.
- That is root, or a person outside a sandbox who is an administrator. Who may change the times is open, the owner's.
- Who is an administrator is asked anew at each call, and for each message to a watcher: a right given or taken counts at once, with no new sign-in (T1813).

**The record** says `why=idle` where the guard ordered the sleep, and `why=nobody` where nobody had been there since the wake before. A sleep by hand or by the lid has an empty `why`.

**TEST and lab images do not sleep by themselves:** `IdleActionSec=infinity`.

**A cost:** logind's idle hint and its time can be read by any program outside a sandbox.

**Tested** in a VM in every build (integrity test G23), with the suspend and the desktop stood in for, the call included. Not tried: with the desktop's own word, a charger pulled out, and on real hardware.

## Appendix A. Evidence

### A.1 Reported sleep drain

All user reports unless stated; none measured by us.

| Machine | Conditions | Drain | Source |
| --- | --- | --- | --- |
| Framework 13, AMD (several boards) | Linux, s2idle | about 0.5–1.2%/h | [forum](https://community.frame.work/t/is-framework-13-amd-s2idle-modern-standby-efficient-enough/46431) |
| Framework 13, Ryzen 7040 | Linux, overnight | 2% to 40% per 8 h | [forum](https://community.frame.work/t/tracking-linux-battery-life-tuning/6665) |
| Framework 13, Ryzen AI 300 | Four USB-C cards, Aug 2025 | about 4%/h | [forum](https://community.frame.work/t/what-sleep-modes-are-supported-by-framework-13-with-ryzen-300-series-cpu/73314) |
| Framework 13, Ryzen AI 300 | Overnight | 30–40% per 8 h | [forum](https://community.frame.work/t/amd-framework-13-unreasonable-battery-loss-when-suspended/77826) |
| Framework 13, Intel 11th gen | USB-A cards fitted | about 1.8%/h (about 1 W) | [forum](https://community.frame.work/t/tracking-high-battery-drain-during-suspend/3736) |
| Framework 13, Core Ultra Series 1 | Innogrit SSD / Solidigm SSD, 2024 | 5–6 W / under 1 W | [forum](https://community.frame.work/t/fw13-ultra-s2idle-huge-power-draw/60714) |
| Framework 12, Intel 13th gen | Firmware 03.07 / 03.08 / with ACPI workaround, Oct 2026 | about 5%/h / 3%/h / 0.9–1.2%/h | [forum](https://community.frame.work/t/high-power-drain-when-suspended-due-to-acpi-table-with-workaround/85433) |
| MacBook Air M2 | Asahi Linux, Jan 2024 | about 2%/h (macOS: about 0) | [Asahi issue](https://github.com/AsahiLinux/m1n1/issues/382) |
| MacBook Air M-series | macOS, overnight | about 2% normal; 10% often reported | [Apple Community](https://discussions.apple.com/thread/256210086), [MacRumors](https://forums.macrumors.com/threads/macbook-air-m3-battery-during-sleep.2447938) |

### A.2 Published targets

| Source | Target | Per hour |
| --- | --- | --- |
| Microsoft certification (HLK) | ≤ 5% of design capacity in 16 h | 0.31% |
| Microsoft SleepStudy | green below 0.33%/h; red at 1%/h or more, or residency below 80% | — |
| ChromeOS design example | 20% left after 8 h of use should give about 30 h of standby | about 0.27 W on a 40 Wh battery (our arithmetic) |
| ChromeOS powerd | "usually at least 14 days of standby" | about 0.3% |
| Windows, Nov 2026 adaptive hibernate | drain "6% or less 70% of the time" (per sleep, Microsoft's testing) | — |

Sources: [HLK](https://learn.microsoft.com/en-us/windows-hardware/test/hlk/testref/36463e42-7d6e-408e-933f-dbf56ea41e65), [SleepStudy](https://learn.microsoft.com/en-us/windows-hardware/design/device-experiences/modern-standby-sleepstudy), [ChromeOS overview](https://www.chromium.org/chromium-os/chromiumos-design-docs/chrome-os-battery-life-overview/), [powerd](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/power_manager/docs/shutdown_from_suspend.md), [Windows blog](https://techcommunity.microsoft.com/blog/windowsosplatform/a-dynamic-approach-to-sleep/4572688).

### A.3 systemd settings this spec relies on

From the systemd 262 manuals ([logind.conf](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html), [systemd-sleep.conf](https://www.freedesktop.org/software/systemd/man/latest/systemd-sleep.conf.html), [inhibitor locks](https://systemd.io/INHIBITOR_LOCKS/)):

- `HandleLidSwitch=suspend` (default), `HandleLidSwitchExternalPower=`, `HandleLidSwitchDocked=ignore` (default; docked or more than one display), `LidSwitchIgnoreInhibited=yes` (default: only low-level `handle-lid-switch` locks stop the lid action), `InhibitDelayMaxSec=5`.
- Inhibitor kinds: `sleep`, `shutdown`, `idle`, `handle-power-key`, `handle-suspend-key`, `handle-hibernate-key`, `handle-lid-switch`; modes `block`, `delay`, `block-weak` (v257).
- `MemorySleepMode=` (v256), `AllowHibernation=`, `AllowSuspendThenHibernate=`, `HibernateDelaySec=`, `HibernateOnACPower=` (v257); suspend-then-hibernate hibernates below 5% or after the delay.
- User sessions frozen at sleep since v256; opt-outs `SYSTEMD_SLEEP_FREEZE_USER_SESSIONS=false` and, for homed's lock, `SYSTEMD_HOME_LOCK_FREEZE_SESSION=false` ([systemd NEWS](https://raw.githubusercontent.com/systemd/systemd/main/NEWS)).
- homed's lock at suspend: `pam_systemd_home` option `suspend=`, off by default ([pam_systemd_home](https://www.freedesktop.org/software/systemd/man/latest/pam_systemd_home.html)).

## Appendix B. Edits other specs would need (for the orchestrator)

- [04-state-model.md](04-state-model.md) section 1.4 and the "Swap, hibernation" row: replace "(from memory, unverified for our config)" with the code reference in section 5.1; point to this spec for the decision on hibernation and on the key during sleep.
- [05-agent-runtime.md](05-agent-runtime.md) section 2, lifecycle: add the keep-awake-on-mains rule of section 5.3, if the owner agrees.
- [09-agent-safety-snapshots.md](09-agent-safety-snapshots.md) and [20-backup.md](20-backup.md): add the power rules of section 5.4.
- [02-desktop-environment.md](02-desktop-environment.md) section 10.9: the compositor items of section 5.5 (lock before sleep, GPU and panel power).
- [08-base-build.md](08-base-build.md): the software-path sleep tests of section 6.5 as image tests.
- [open-questions.md](open-questions.md): Q115's row, and new questions from section 9, among them the D117 and D119 conflict on the Macs.
