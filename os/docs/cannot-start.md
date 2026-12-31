# The screen of a computer that cannot start

What the screen says and why is decided in D425 (task T1540). This is the program that shows it: `os/files/stop/`, built by `rouge/cannot-start.bst`.

## Where it is

The signed program is `EFI/Linux/rouge-cannot-start.efi` on the EFI partition. systemd-boot lists what lies there by itself: the program's `.osrel` section gives it the sort key `rouge-cannot-start`, so it comes after bootc's entries, and first only once they are all out of tries.

It also carries a `.linux` section of a few bytes, though there is no kernel in it. systemd's own readers of `EFI/Linux` (`bootctl`, the login service) take a program as readable only with `.osrel` and `.linux`; without the second they try it 256 times and write a line each, for every question (T2113). With it they read it once and list it as a unified kernel entry, "Help with starting", after bootc's. systemd-boot does not look at the section, bootc looks in `EFI/Linux/bootc` alone, and `rouge-update` counts versions from `loader/entries`. A `systemctl kexec` that found the screen to be the default, which is only when every version is out of tries, would refuse it as no kernel.

The login service therefore lists the screen, as "Help with starting", among the entries a restart can choose: a later "restart into…" choice in Settings has to leave it out or name it on purpose.

So a person who opens the loader's menu sees one entry more, "Help with starting", also beside another system. It is in our loader's menu only: the firmware's own list of systems has no entry for it.

It is not an entry in `loader/entries`, because bootc takes that folder as its own: it replaces it whole at every update and going back, and its rollback asserts that there are exactly two entries.

- `/usr/libexec/rouge/keep-screen` copies it there at every start (to the boot partition, where the boot images have one of their own: [install.md](install.md)), where the loader is kept current (`systemd-boot-update.service`), and writes only what differs. It comes with the first start that runs the unit.
- The installer writes it before anything else, with `installation` in `EFI/rouge/cannot-start.words`. The installed system's first start removes that file. A disk cut before bootc has written the loader still holds nothing the firmware starts. In partitions given beside another system ([install.md](install.md)) it is written once the root names its start-up partition, and the word goes before the system gets its name, so a finished one never says that it did not finish.
- `rouge-esp-pieces` takes a one-shot that names it as the start that follows it.

## What it is

A UEFI application of ours in one C file, built with clang and lld-link from freedesktop-sdk. No EFI library, no font engine, no prebuilt piece. About 60 KB on each architecture, most of it letters.

- `/usr/lib/rouge/stop/cannot-start.efi`, and `.efi.signed` beside it after `os/tools/seal-image`, which signs it with the key of the boot loader.
- It needs the firmware's keys, and its graphics or its text screen. It reads the boot entries on the partition it was started from, to say which version failed and to offer the earlier one.
- A choice of a version is the loader's one-shot variable (`LoaderEntryOneShot`): nothing on a disk is written.
- It switches off the firmware's 5-minute watchdog, and turns the computer off after 5 minutes without a key.

## How it looks

With the firmware's graphics the program draws the screen itself. One block in the middle: the words on the left, the QR code (on a white square with round corners) on the right, under the words where the screen is too narrow. The first line of a screen is its heading; a bar marks the chosen line.

The letters are Inter's, the desktop's font (SIL Open Font License 1.1, its text installed in `/usr/share/licenses/rouge-cannot-start/`). `glyphs.c` rasterises them at build time with FreeType: only the characters the two screens use, smooth edges in 16 steps, run-length packed, at a body and a heading size for screens about 768, 1080, 1600 and 2160 pixels high. The height picks the pair.

Without graphics, or where not even the smallest letters fit, the screen is the firmware's plain text, without the QR code. With graphics nothing is written to a serial console.

## What a caller tells it

| How | What |
| --- | --- |
| `installation`, in `EFI/rouge/cannot-start.words` or the load options | Show the words for an installation cut before its end |
| `wait=SECONDS`, the same way | Turn off sooner than after 5 minutes (tests) |
| Variable `RougeStartFailed`, vendor `4466e527-f888-45c4-be44-918f1fb07fb6` | One letter, where the last start failed, then optionally a space and the version |

It writes `RougeStartScreen` (same vendor): the screen, the code and what was chosen.

The code is the letter and the version's number. `A`: nothing was written down, every version is out of tries. `E`: the installation did not finish. `B`: emergency mode or a failed unit. `C`: no sign-in screen. `D`: the initramfs.

## A start that fails in the running system

One program counts in both places, `90rouge-boot-failed/rouge-boot-failed.sh`, installed for the running system as `/usr/libexec/rouge/count-failed`. It mounts the EFI partition the loader started from and, for an entry without a counter, renames it to `NAME+2-1.conf`: one try of three used. An entry the loader already counts is left as it is. It writes `RougeStartFailed` (the letter, the version, the first failed unit). An entry with a counter is counted where the loader says it did (`LoaderBootCountPath`) and a try was left: it moves the counter of one without tries too (`+0-4`). It mounts the partition only where one alone has its id: with a copy of the disk attached, which has the same ids, nothing is renamed on either. What is certainly no entry of bootc's, such as the installer's stick, only restarts. Where a person chose that Windows starts by itself, it also names this version as the next one to start while it has a try left ([install.md](install.md), "When a new version does not start"). If no entry can be counted, `RougeStartRetries` counts, also for a version without tries that the loader starts all the same because a default names it: the third restart asks the loader for this screen once, and after that, or where no variable can be written or read, the computer turns off after 5 minutes and does not restart. The screen, once shown, leaves the count at 2.

`emergency.service` and `rescue.service` run `/usr/libexec/rouge/boot-failed` in place of a shell, in every image: it counts (`B`) and restarts, and only where the count says so; else it turns the computer off. Nobody is waited for: emergency mode stops every session. A failure after the start had finished costs a try too, which the next good start gives back. What a failed start does never waits for what it says: the lines for the console are written by a shell that nobody waits for; in the initramfs the units that run the hook have no terminal, and PID 1 writes no status line (`ShowStatus=no`), so what failed is read in the journal.

A limit: a version that was good and now stops before any of these, such as a kernel panic at once, restarts without being counted.

`rouge-boot-fallback.service` waits up to 10 minutes while other units run. That is safe: `rouge-update` refuses to install while a version given up is not set aside, the hardware pieces' units take the loader's order, which puts that version last, and bootc's own update timer is off.

In the initramfs a failure ends in dracut's emergency script, which restarts (`rd.shell=0`). Just before, it runs the same program as a `shutdown-emergency` hook (`D`).

## A start with no sign-in screen

`rouge-screen` (today in the TEST image only, as the sign-in screen is) counts a start as failed (`C`) when all of this holds: a display is connected, no screen has been in front and nobody has been there in this start, at least three attempts of 20 s have ended, and 120 s have passed, on a clock that stands while the computer sleeps. An attempt under which a card's driver changed is not counted. A computer that is neither new nor has an account (`no-account`) has nothing to try again and is counted at once; so is one where logind has not answered for two minutes and no person's folder is open. What counts is a unit of its own (`rouge-start-failed@.service`), with no time limit. A screen that came and was lost later restarts nothing, so a long repair of a folder at a sign-in (T1621) is no failed start.

Until a screen has been in front, `rouge-update boot check` does not call the start good (`rouge-screen --waiting`). Without that, the counter would come off before the two minutes were up, and the versions would never run out of tries.

The one switch is `keeps_text_login` in `rouge-screen`: the TEST image ships `keeps-text-login` (`test/session.bst`), so that a start without a screen ends at the text login and nothing is counted. The credential `rouge.test.cannot-start` turns that off for a test.

The journal says when the first screen was in front: `rouge-screen: NAME is in front N s after the start`.

## The word of a slow start

25 s after the kernel's first line (`rouge-screen-word.timer`), a start that still owes a screen says "This computer is still starting. It can take a few minutes." (T2452; the words are in one line of `rouge-screen`). `rouge-screen --word` writes it on terminal 1 with the kernel's console, which ends the start-up picture, and loads the 16 by 32 letters that the image has. It takes no lock, switches no terminal and counts nothing. It is seen while no attempt holds the graphics card: before the first one, between two of them, and during one that has not yet committed a picture to the screen. From an attempt's first commit until it gives the card back, the start-up picture (or black) stands in front of it, and `rouge-screen` draws the word again when the attempt has ended. Once a screen or a person has been seen it is cleared. A setup says it is ready before its first frame, so one that never drew counts as seen.

So that no line of systemd's ends the picture or lands on the word, an image with a sign-in screen and no text login has `ShowStatus=no` (`60-rouge-no-status.conf`); the TEST image keeps its lines.

## After a failed start

A later start that is good takes the counter off (the trial of [install.md](install.md)), and `rouge-boot-clear.service` notes the variables in the journal and removes them. A good computer's starts run none of this: the shells are started by failure only, and the clearing unit has a condition on the variables.

A version out of tries is set aside once the other one is good, or once it has run for 10 minutes without being good.

## The words and the address

`words.en` holds both screens; `address` holds where to get help, which is also in the QR code (`https://ADDRESS?code=CODE`, nothing else: no serial number, nothing that names the computer). The build writes both into the program and refuses what cannot be shown.

**The address is not known yet** (`example.invalid`). `os/tools/seal-image` refuses to sign it with any key that does not call itself a test key; the lab's does.

The QR code is made when the screen is shown, since the code differs: about 150 lines in the program. Preparing it for each version at build time would need a QR library among the sealing tools and a way to add the pictures to the program before it is signed.

## Tests

`os/tests/cannot-start.py`, in the integrity workflow under Secure Boot (its header says how to run it by hand). Boot entries on a small disk stand in for installed versions.

| Test | What |
| --- | --- |
| C1 | No version has a try left: the loader takes the screen; its words, code and record, as plain text (no graphics) |
| C2 | Drawn, at five sizes (one of them upright): the block in the middle, the bar moves, a decoder reads the QR code |
| C3 | "Try the earlier version" starts it |
| C4 | "Try again" starts the newest |
| C5 | One version: no earlier one offered; turns off unless a key is pressed |
| C6 | The installation's words, as text and drawn; "Turn off" |
| C7 | A version with a try left: the loader takes it, not the screen |

Updates test G9 (`os/tests/updates.py --trial failed`, part GF) starts an installed system whose default names a version that fails at every start: six starts, then the screen.

## Limits

- ASCII only: the letters rasterised are those the words use. Other languages need their words and letters added.
- Seen in QEMU only, never on a real computer.
