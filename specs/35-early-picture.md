# 35. A full-resolution picture early in start-up

**Status: decided on 2026-12-26 by the owner ([D424](../decisions/D424-a-picture-of-ours-from-before-the-kernel.md)): option 1 below is built and on `main` since that day, with a plain placeholder until the owner gives the picture (task T217; [What is built](#what-is-built)). Investigated 2026-12-18; tried on the lab desktop on 2026-12-26 ([What the lab desktop showed](#what-the-lab-desktop-showed)). It is not on the critical path of [os-plan.md](os-plan.md).**

The owner, 2026-12-18: "it would be nice to have full resolution video earlier on than most PCs do. macOS on macs is able to display a full resolution Apple Logo very early in the boot process. Let's investigate what we can do."

How it was studied: reading of the kernel's, systemd's and Nvidia's open driver's source and documentation, and experiments in QEMU with our own kernel and boot stub (x86_64 under emulation, so only the order of events counts, not the times). The lab desktop was read once (what its firmware hands over, when the driver takes the screen) and not changed. No build was used. The screen dumps of the experiments ("shot A" to "shot I" below) are kept outside the repository; what each showed is said where it is cited.

## Summary

- On a normal PC the firmware already gives the kernel a framebuffer at the screen's own resolution. On the lab desktop that is 2560x1440. Resolution is not the problem. What is missing is a picture of ours, and a way to keep it on screen.
- The cheapest picture of ours is a `.splash` section in our signed kernel image (UKI). systemd-stub draws it before the kernel starts: in the first fraction of a second after the firmware, at the firmware's resolution. It is measured into the TPM before it is drawn. It costs one BMP of 0.2 to 0.5 MB and no start-up time.
- Today our kernel throws that picture away at 0.75 s. The framebuffer console (fbcon) takes the screen when simpledrm registers and clears it, even with no text to print. Our kernel does not enable `CONFIG_FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER`. Turning that on, with `quiet`, keeps the picture until the real graphics driver loads.
- On a PC with an Nvidia card the picture stays too, as long as no text console is on the screen. From the driver's source we had concluded the opposite; the lab desktop showed that the picture outlives the driver's start and is there until the compositor takes the screen. Intel (fastboot) and AMD APUs (seamless boot) should keep it as well; neither was tried.
- What is left between our picture and the desktop is one short black moment, as the compositor sets its mode. That is the desktop's to close (option 2).

## 1. What decides the resolution the firmware hands over

**The chain.**
- The graphics card's UEFI driver (GOP, Graphics Output Protocol) sets the display mode. For a discrete card it comes from the card's option ROM; for integrated graphics it is part of the firmware.
- The firmware's console layer chooses among the GOP's modes.
- The operating system receives the mode that is current at hand-over. The kernel reads it as `screen_info`, and sysfb turns it into a "simple-framebuffer" device that simpledrm drives.

**Most machines give the native resolution.**
- Microsoft's firmware requirements for Windows machines say that UEFI "must attempt to set the native resolution and timing of the display by obtaining it from the EDID". If it cannot, it must use the same aspect ratio and never go below 1024x768 (Microsoft HLK, "System.Fundamentals.Firmware.UEFIDefaultResolution" / hh997769).
- That is why the lab desktop gets 2560x1440 from its Nvidia GOP through the KVM's EDID.

**Machines where it is not native.** Sources are forum and bug reports, so treat this as a list of known cases, not a census.
- CSM (legacy BIOS compatibility) is on. The card then runs its legacy VGA BIOS, and the first framebuffer can be VGA-like or low resolution (Arch forum 291241).
- Old UEFI firmware, or cards without a GOP ROM. These start at 800x600 or 1024x768 (Fedora "PlymouthUseSimpledrm" change page).
- Nvidia GOP with some screens. It negotiates the first detailed EDID timing, but some firmware only offers 1024x768, 1080p or a scaled mode. With no fitting mode it falls back to 640x480 (EVGA forum; Nvidia developer forum on Orin).
- Screens whose EDID the GOP cannot use: very high resolutions (5K, 8K), docks and KVMs, several screens at once. This is our inference from the cases above.
- Virtual machines. OVMF's default has been 1280x800 since 2022; it was 800x600 before (edk2 patch by G. Hoffmann). In our test, OVMF gave the screen's size when QEMU's VGA device announced one through EDID (`-device VGA,xres=2560,yres=1440,edid=on` gave 2560x1440, shot H). Otherwise it gave 1280x800.

**The boot loader stage.**
- systemd-boot's `console-mode` in `loader.conf` takes `0`, `1`, `2`, `auto`, `max` or `keep`. The default is `keep`, which changes nothing (loader.conf(5)).
- systemd-boot only calls the text console's SetMode, never the GOP's SetMode directly (systemd `src/boot/console.c`). On edk2-based firmware a text mode is tied to a GOP mode, so a text mode change can change the resolution. That last point is our inference.
- systemd-stub never changes the mode. Its splash code only draws (`src/boot/splash.c`).
- In our test, `console-mode max` left OVMF at 1280x800 (shot I).

**What we could do when the firmware does not give the native mode.**
- A small piece of EFI code would:
  1. read the preferred timing from `EFI_EDID_ACTIVE_PROTOCOL`;
  2. find the matching GOP mode;
  3. call `GOP->SetMode` once, before the stub draws.
- It would live in systemd-boot (a patch) or in our own signed EFI binary.
- Cost:
  - one mode set in firmware: the screen blanks for roughly 0.5 to 2 s on an external screen (inference);
  - one more signed and measured binary, or a patch on systemd-boot that we carry;
  - the risk of a firmware that lies about modes.
- Only worth it if we see such machines among our targets. Not for the lab desktop.

## 2. What can be drawn, and when (earliest first)

| Option | First pixel | Adds to the image | Adds to start-up | Measured and signed |
|---|---|---|---|---|
| Firmware's own logo (BGRT), kept | Firmware | Nothing | Nothing | Firmware's |
| `.splash` in the UKI, drawn by systemd-stub | When the stub runs, before the kernel | BMP size: 0.16 MB for a 400x400 8-bit logo, 0.48 MB at 24-bit, 11 MB for a 2560x1440 full screen | About the time to read and hash the BMP: milliseconds (inference) | Yes: a UKI section, measured into PCR 11 by the stub before it is drawn, signed with the UKI |
| Kernel's own logo (`CONFIG_LOGO`) | fbcon takeover, about 0.75 s | Kernel size | None | Inside the kernel |
| Splash program in the initramfs (Plymouth) | When it starts in the initramfs | Not measured; a few MB (inference) | Not measured | In the initramfs, so inside the UKI |
| Our own small DRM program | When it starts | Not measured; a few hundred KB (inference) | Not measured | Inside the image or the initramfs |

**Firmware logo kept (BGRT).**
- This is what "flicker-free boot" in Fedora keeps. The pieces:
  - the boot menu is hidden;
  - fbcon's deferred takeover, `CONFIG_FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER`: fbcon takes the screen only when text is first written to the console (kernel commit by H. de Goede, 2018; `fbcon=nodefer` turns it off);
  - `quiet`, so that nothing is written;
  - i915 fastboot on by default for Skylake and later, so the Intel driver does not set a mode;
  - Plymouth's `bgrt` theme, which draws the firmware's logo again with a spinner under it;
  - GDM taking over from Plymouth without a blank (Fedora wiki "Changes/FlickerFreeBoot").
- The kernel's efifb also copies the BGRT picture onto its framebuffer (`video=efifb:nobgrt` turns it off). We use simpledrm, not efifb, so that copy does not apply to us. This is our reading of the configuration: `SYSFB_SIMPLEFB=y`.
- What it shows on the lab desktop is the maker's logo, not ours. In QEMU, with nothing binding a console to the framebuffer, the firmware's picture stayed to the end (shot F).

**`.splash` in the UKI.** Sources: systemd-stub(7), ukify(1), systemd `src/boot/splash.c`, `src/fundamental/bmp.c`, `src/boot/stub.c`.
- Format:
  - an uncompressed Windows BMP at 1, 4, 8, 16, 24 or 32 bits per pixel;
  - compression must be none or bitfields, so RLE is refused;
  - pixel data is limited to 64 MiB.
- How it is drawn:
  - The stub first fills the whole screen with black. On Apple firmware it fills grey (0xc0).
  - It then draws the picture centred, in physical pixels, never scaled.
  - So one BMP looks half as large on a 2560-wide screen as on a 1280-wide one (shots C and H).
  - A picture larger than the screen is not centred. Whether it is drawn at all was not tested.
  - The firmware's logo is replaced within milliseconds by ours (shot A-03 against A-01).
- Measurement: the stub measures the sections first, then draws ("Show splash screen as early as possible, but after measuring it", `stub.c`). The man page lists the splash among the sections measured into PCR 11.
- How to add it: `ukify build --splash=FILE`. In our build it is one argument in `os/tools/seal-image`, after the `--` of `bootc container ukify`. It is signed with the rest of the UKI, so measured boot and Secure Boot need no new step. A change of picture is a change of UKI, like any update.
- Timing: it is drawn as soon as systemd-boot has loaded the UKI, before the kernel's first line.
- What the kernel does with it:
  - Nothing, as long as nothing draws on the framebuffer.
  - simpledrm's registration alone leaves the pixels untouched (shot C, 44 s).
  - fbcon's takeover clears them (shots A-07, B-07).

**Kernel's own logo.**
- fbcon draws it in the top-left corner after clearing the screen, at takeover.
- It is not centred or seamless, and it needs a kernel rebuild. Not useful here.

**Plymouth.**
- It runs on simpledrm before the real driver, by default in Fedora 42 (Fedora wiki "Changes/PlymouthUseSimpledrm"). Without that, it waits for the real driver and falls back to text after a timeout.
- What it would bring:
  - an animation;
  - text prompts drawn in the picture (passwords);
  - a re-draw after the real driver takes over;
  - a hand-over to the display manager with `plymouth quit --retain-splash`.
- What it would cost:
  - an element: we did not check whether freedesktop-sdk has one;
  - putting `drm` and `plymouth` back into the dracut configuration, which today leaves them out on purpose (`os/files/bootc/dracut-rouge.conf`);
  - its size and its start time in our 1.07 s initramfs were not measured.
- We have no prompt in the initramfs (no LUKS, `rd.shell=0`), so its main gift would be animation. Not first.

**Our own small DRM program.**
- A few hundred lines that open the DRM device and draw the same picture at the same place.
- It is useful after the real driver has taken over (section 3), not before: before that, the stub's picture is already there.
- It would be started by udev when the new card appears.

## 3. Keeping the picture across hand-overs

**Firmware to kernel.**
- What is needed, all from mainstream practice (Fedora, as above):
  - `CONFIG_FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER=y`;
  - `quiet` (systemd then shows status only on errors and slow jobs);
  - `loglevel=3`;
  - `vt.global_cursor_default=0`.
- With deferred takeover the first text written to the console still brings fbcon in. A failure then shows text, which is what we want.
- Our kernel today:
  - `FRAMEBUFFER_CONSOLE=y` and `DEFERRED_TAKEOVER` not set;
  - `SIMPLEDRM=y`, `SYSFB_SIMPLEFB=y`, `FB_EFI=y`;
  - `LOGO` not set;
  - `DRM_PANIC=y`, which draws a panic screen on the DRM device itself, independently of fbcon.
- So in QEMU, `quiet` alone was not enough (shot B).
- `fbcon=map:9` binds the consoles to a framebuffer that does not exist. It keeps the picture with today's kernel (shots C, D, G), but it never shows text on the screen, even on failure. It is fit for an experiment, not for the product.

**Simple framebuffer to the real driver.**
- Intel (i915, xe): fastboot inherits the firmware's mode and does not set one. It is on by default since Skylake (intel-gfx list, 2019).
- AMD:
  - "Seamless boot" skips the mode set. It is on by default only on APUs, for the built-in panel. It was first enabled for Van Gogh and hung some DCN 3.2 parts (amd-gfx list, 2023).
  - On discrete cards a full mode set is the default (inference from that thread).
  - `amdgpu.seamless=1` forces seamless boot and has blanked some machines (kernel bugzilla 218483).
- Nvidia: we read open-gpu-kernel-modules at our pinned 620.85.02, `kernel-open/nvidia-drm/nvidia-drm-drv.c`. With `fbdev=1`, which `os/files/nvidia/nvidia.conf` sets, it:
  1. takes NVKMS modeset ownership;
  2. removes simpledrm (`aperture_remove_conflicting_pci_devices`);
  3. tells NVKMS that the firmware console is gone (`framebufferConsoleDisabled`);
  4. starts its own fbdev client (`drm_client_setup`), which sets a mode on a newly allocated buffer.
- Nvidia's README says nothing about keeping the boot picture, and we found no option for it. The coordinator's reading on the lab (console to a dummy device, then back to a framebuffer device at 4.0 to 4.2 s) matches this path.
- **Conclusion for Nvidia, corrected on 2026-12-26:** from the source we expected a black screen at the takeover. On the lab desktop it stays black only when a text console is on the screen. With none, nothing asks the driver's fbdev client to show its buffer, so no mode is set and the card goes on showing the firmware's picture. The reason is our reading; the picture that stays is what we saw. The signal did not drop in any of the pictures taken.
- With `fbdev=0`, nvidia-drm skips the removal of simpledrm. The picture might then stay until the compositor's first mode set. This is our inference from the code. It leaves two DRM devices (simpledrm and nvidia), which is why some kernels refuse simpledrm when `nvidia-drm.modeset=1` is set (kernel-ark MR 1788). It is a second experiment, not a fix.

**Driver to compositor.** What to ask of the desktop team:
1. At start, read the current state of the connector, CRTC and plane before changing anything.
2. If the mode is already the one wanted, make the first atomic commit without `DRM_MODE_ATOMIC_ALLOW_MODESET`, so that no mode set happens.
3. Never commit a black or empty buffer first. The first frame shown is a finished frame.
4. Make that first frame contain the same picture, pixel for pixel: the same file, centred in physical pixels, unscaled, on the same background. The change of owner is then invisible; the desktop can fade from it.
5. On Nvidia, start as soon as the card is ready. The time from the driver's takeover (about 4 s) to the compositor's first frame is the black gap.

- Read by the desktop team in Smithay, at the commit the test compositor uses (2026-12-18): the DRM device must be opened without disabling the connectors (the test compositor asks for them to be disabled, which resets every CRTC and blanks the screen); and Smithay's DRM compositor avoids a mode set only when the state it is about to commit equals the state read from the kernel. Whether a new mode blob for the same mode counts as a change has to be checked on hardware.
- Built in the compositor for the sign-in screen and the setup of a new computer (T1631, 2026-12-28); the detail is in its README, "The hand-over from the start-up picture":
  - Points 1 to 4 hold on a virtual card with one screen, with both renderers. The first frame is the picture of `splash.bmp`, pixel for pixel, and the first finished frame follows it. There is no fade.
  - A screen that is lit in the wanted mode gets no mode set. One that is dark or lit in another mode gets one, and that frame already holds the picture.
  - A new mode blob for the same mode is no change to the virtual card's kernel driver. On hardware this was not looked at yet; the compositor's log says at each start whether its first commit sets a mode.
  - A person's own session has no picture. It starts in front only after a crash, and shows the plain color of the cover first.
- Fedora's equivalent is Plymouth keeping its last frame (`--retain-splash`) while GDM puts up its own (Plymouth list, 2019). We found no source on whether mutter or KWin commit without a mode set; this is believed, not confirmed.

**On a PC with an Nvidia card.** The picture holds from the firmware to the compositor (seen on the lab desktop). The black moment that is left is the compositor's own first mode set, the same as on any other card.

Making the gap short is in our hands. Making it zero is not.

## 4. Where text must still be reachable

- **A failure in start-up.** With deferred takeover, any text written to the console (systemd's error lines, "A start job is running...", the kernel's warnings) brings fbcon in and shows it. `DRM_PANIC` draws a panic screen with a QR code on the DRM device in any case.
  - The initramfs restarts the machine instead of offering a shell (`rd.emergency=reboot`, `rd.shell=0`). A failure there must leave its reason in the journal or on the serial line, not only on the screen.
- **Password or recovery prompts.** There is none before the desktop today: no LUKS, and home folders unlock at sign-in. If one is added before the desktop, it needs Plymouth or a prompt of our own drawn in the picture.
- **The boot menu.** systemd-boot with timeout 0 still shows its menu when a key is held at start (loader.conf(5)). That is the way to an earlier deployment, and it switches to text, which is fine.
- **A key to show messages.** Switching to another virtual terminal (Ctrl+Alt+F2) writes text and brings fbcon in. Plymouth's Esc key is the other usual answer. Nothing more is needed now.
- **TEST and dev images.** They are for reading text:
  - keep their command line as it is: no `quiet`, `console=tty0` and the serial line;
  - a `.splash` is harmless there: it shows for a fraction of a second, then the text replaces it (shot A);
  - `quiet` would also silence the kernel on the serial line that the tests read, so it must not go into the TEST image.
- **The product image.** Gets `quiet loglevel=3 vt.global_cursor_default=0` through `console-kargs` in `os/elements/oci/image.bst`, and the kernel option.

## 5. Apple Silicon (pointer for the Mac hardware project)

- iBoot sets up the display at the panel's resolution and shows the Apple logo.
- m1n1 stage 1 reads the framebuffer's address from iBoot's boot information and draws its own logo over Apple's (Asahi progress report, January-February 2021).
- The chain is m1n1 stage 1, then m1n1 stage 2 (device trees and U-Boot), then U-Boot's UEFI. On UEFI, systemd-boot or GRUB, then Linux, "as on any other UEFI+FDT platform" (Asahi "open-os-interop"). U-Boot needed patches for the 30-bit framebuffer.
- So systemd-stub's `.splash` works there too, at the panel's resolution. Two things to know (from `splash.c`):
  - it fills the screen grey (0xc0), not black, when the firmware vendor reads "Apple";
  - under U-Boot the vendor reads "Das U-Boot", so it fills black (inference).
- Whether Apple's display driver (DCP) keeps the inherited picture when it takes over was not checked. That is the Mac project's question.

## 6. What others ship

- **Fedora Workstation.** The reference on Linux:
  - hidden boot menu;
  - deferred fbcon and `quiet`;
  - i915 fastboot;
  - Plymouth's `bgrt` theme (the maker's logo plus a spinner), running on simpledrm since Fedora 42;
  - GDM taking over from Plymouth without a blank.
  - On Nvidia and on discrete AMD cards it still blinks at the driver's takeover.
- **Ubuntu.** The firmware logo with a spinner (Plymouth `bgrt`/spinner themes), opt-in from 19.10 and default later. It had a bug in 20.04 where the maker's logo came back mid-start (Launchpad 1861470).
- **Pop!_OS** ships a Plymouth theme on the BGRT background.
- **SteamOS** (Steam Deck). The Deck's own firmware and AMD APU make seamless boot possible. The one source found, a user post, says a static logo shows through start-up, then Steam's video. Weak source.
- **ChromeOS.** The closest to seamless on a PC:
  - frecon replaces the kernel's console, draws the splash, and holds the screen until Chrome signals that the login screen is visible;
  - on Intel the kernel skips re-initialising the display, which removes the blank between the firmware's splash and login (coreboot list).
  - ChromeOS controls the firmware, the hardware and the driver.
- **macOS on Macs.** iBoot draws the logo at native resolution, and the same display stack carries it into the system. Apple owns every layer.
- **Windows.** Keeps the maker's BGRT logo and adds a spinner. Its display drivers inherit the firmware's mode where they can. That is our inference; we did not search it.

## Options, ranked

1. **`.splash` in the UKI plus deferred fbcon takeover and `quiet` (product image).**
   - Gives: our picture at the firmware's resolution from before the kernel until the compositor. Seen with an Nvidia card; expected on Intel and AMD APUs.
   - Costs:
     - a BMP of 0.16 to 0.5 MB in the UKI;
     - one kernel option, which means one kernel rebuild;
     - three kernel arguments in the product image;
     - no start-up time.
   - Breaks: screen text in the product image, unless something fails.
   - Depends on: a picture from the owner or the desktop team; the kernel element accepting one more `scripts/config` line.
2. **The compositor's first frame is the same picture, with no mode set when the mode is right.**
   - Gives: a hand-over without the black moment.
   - Costs: work in the desktop, a rule in its spec.
   - Depends on: the compositor existing.
3. **A small re-draw after the Nvidia takeover** (a udev-started DRM client, or Plymouth).
   - Gives: a shorter gap only if the compositor starts much later than the driver.
   - Costs: a program and its service; for Plymouth also an element and drm in the initramfs.
   - Not needed: the picture stays through the driver's start (lab desktop, 2026-12-26).
4. **`nvidia_drm fbdev=0` experiment.**
   - Might keep simpledrm's picture until the compositor.
   - Costs: two DRM devices, and possibly a compositor that picks the wrong one.
   - Not needed any more, for the same reason.
5. **Keep the firmware's BGRT logo instead** (no `.splash`).
   - Costs nothing beyond option 1's kernel changes, but shows the maker's logo, not ours.
6. **Choose the native GOP mode ourselves** in the boot loader.
   - Only for machines whose firmware does not.
   - Costs: a firmware mode set (a blink) and a patch or a signed binary.
7. **The kernel's own logo.** No: it is drawn in a corner after clearing the screen.

## What cannot be had, and why

- **One BMP that is the same size on every screen.** The stub draws in physical pixels and never scales. A scaled picture needs a program after the kernel: Plymouth, ours, or the compositor.
- **The native resolution on firmware that does not offer it, without a visible mode set.** A mode set has to happen somewhere, and the earliest place is the boot loader.

## What the lab desktop showed

Tried on 2026-12-26, on the lab desktop (Nvidia card, 2560x1440), with the kernel and the start-up files of `main`'s test image. Only the start file was made again: with a white placeholder on black, 512x512, and with `fbcon=map:9 vt.global_cursor_default=0`. No image was built. The file was started once, by a one-time choice in the boot loader, and removed. The screen was photographed several times a second, in that start and in the usual one after it.

| Moment | The usual start of the test image | With the picture |
| --- | --- | --- |
| Before our file starts | The maker's logo | The maker's logo |
| Before the kernel | The maker's logo | Our picture, at the screen's own resolution |
| The kernel and the first services | Text | Our picture |
| The Nvidia driver has started | A nearly empty text screen | Our picture |
| The compositor takes the screen | Black, for a moment | Black, for a moment |
| Then | The desktop | The desktop |

- The boot loader leaves the picture alone, and so do simpledrm and Nvidia's driver.
- The one gap is the compositor's first mode set.
- Not shown by this: the product's own way, the kernel's deferred takeover in place of `fbcon=map:9`. It leaves the screen alone in the same way until text is written.

## What is built

On `main` since 2026-12-26 (T217). How it works in detail and how it is checked: [os/docs/sealing.md](../os/docs/sealing.md), section 2.7.

- **The picture** is the `.splash` section of the signed start file, taken from `/usr/share/rouge/splash.bmp` of the image. The placeholder is a white disc on black, 480 by 480 pixels, made by `os/files/splash/make-splash`.
- **The kernel** leaves the screen alone until there is text to show (`FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER`), and draws no logo of its own. This holds for every kernel we build.
- **The product images** start with `quiet`, `loglevel=3` and `vt.global_cursor_default=0`. The test and development images keep their text, so there the picture is gone at the kernel's first line.
- **Messages.** The screen and the serial console show the kernel's levels 0 to 2 only; all of them are in the journal. systemd still says on the screen when a unit fails or takes long.
- **Today** a product image ends its start at a text login, so the picture stays until that prompt. Once the sign-in screen is in the product image, it is to stay until that screen's first frame (T1631).

## The first experiment, for the lab desktop

*Done on 2026-12-26 in a smaller way than planned here: the start file alone, with no image build.*

**Goal.** See our picture at 2560x1440 before the kernel. See it kept through simpledrm (0.75 s). See exactly what happens at Nvidia's takeover (about 4 s) and at the test compositor's first frame.

**Approach.** It uses `fbcon=map:9` rather than the kernel option, so that the kernel is not rebuilt. The lab runs the TEST image, and the TEST image must keep its text on the serial line, so `quiet` is not used. This keeps it to one CI run, on a work branch only.

**Changes, on a branch `base/early-picture`.**
1. A picture: `os/files/bootc/splash.bmp`.
   - Uncompressed BMP, 8-bit or 24-bit, black background (0,0,0).
   - About 512x512 for a 2560x1440 screen.
   - A placeholder until the owner gives one. Any tool that writes an uncompressed BMP will do.
2. Install it in the image: one line in `os/elements/rouge/bootc-config.bst`, for example
   `install -Dm644 splash.bmp "%{install-root}%{datadir}/rouge/splash.bmp"`.
   Use the element's own variables and source list.
3. Put it in the UKI: in `os/tools/seal-image`, step 4, add `--splash /target/usr/share/rouge/splash.bmp` to the ukify arguments after `--`. Only when the file exists, so that older images still seal.
4. Branch only, not for main: in `os/elements/oci/test/image.bst`, add `"fbcon=map:9", "vt.global_cursor_default=0"` to `console-kargs`.
5. Start the build by hand with the lab image:
   `gh workflow run base.yml --ref base/early-picture -f lab-disk=true`
   It pushes `ghcr.io/rougeos/rouge-lab:<commit>`.

**On the lab** (the coordinator; tools in `lab/README.md`):
1. Get the state before:
   - `lab/ssh.sh 'bootctl status; cat /proc/cmdline; cat /sys/firmware/acpi/bgrt/{status,xoffset,yoffset}'`
   - the `loader.conf` content (path from `bootctl status`): check `console-mode` and `timeout`.
2. Install: `lab/update.sh ghcr.io/rougeos/rouge-lab:<commit>`.
   - It tries the new entry once and returns to the previous one by itself if the image does not come up.
   - Nothing here touches the disk layout or the firmware.
3. Restart and take pictures as fast as the KVM gives them, for 40 s from the moment the screen lights:
   - Keep `lab/kvm-view.py` running so that the stream is open.
   - Run `lab/kvm.sh shot ep-$(date +%s.%N)` in a loop.
   - A "Service Unavailable" means no video signal. Note when it happens: it tells whether Nvidia's mode set drops the signal.
4. Read the times, then match the pictures to them:
   - `lab/ssh.sh 'journalctl -b -k -o short-monotonic | grep -E "simpledrm|nvidia|Console|fb0|fb1|fbcon"'`
   - `systemd-analyze`
   - the time of the test compositor's first frame, if `lab/graphics-test.sh` is run.
5. Expected:
   - the maker's logo;
   - our picture, centred and unscaled, before the kernel's first line;
   - the same picture unchanged at 0.75 s;
   - black (and maybe no signal) at about 4.0 s;
   - no text on screen. Text stays on the serial line and in the journal.
6. Way back:
   - `lab/update.sh` with no argument returns to `rouge-dev:latest`.
   - If the new entry does not start, update.sh's fallback does it.
   - The changes are only in the UKI and its command line. The previous deployment carries neither.

**Second step, after the first is read.** For the product image:
- add `scripts/config --keep-case -e FRAMEBUFFER_CONSOLE_DEFERRED_TAKEOVER` in `os/elements/kernel/linux.bst`, next to the other `scripts/config` lines;
- add `"quiet", "loglevel=3", "vt.global_cursor_default=0"` to `console-kargs` in `os/elements/oci/image.bst` and `os/elements/oci/nvidia/image.bst`;
- drop `fbcon=map:9`.

The kernel option changes the kernel's cache key, so that run rebuilds the kernel.

## Not verified

- The kernel's deferred takeover on a real machine; the lab desktop was tried with `fbcon=map:9`.
- Any computer but the lab desktop.
- Times. QEMU ran under emulation, so only the order of events counts.
- The size of Plymouth, its start time, and whether freedesktop-sdk has it.
- Mutter's and KWin's first-commit behaviour.
- Apple's DCP driver hand-over.
- A picture larger than the screen.
