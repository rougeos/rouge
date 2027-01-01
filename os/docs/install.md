# Installing the TEST/dev image on a machine

How to put the TEST/dev image on a disk of your own, from a USB stick, and update it (task T214).

What is published (D189), for x86_64 and aarch64, without a login:

- The image, `ghcr.io/rougeos/rouge-dev`. `rouge-dev:latest` is the newest image of `main` whose run passed every test (section 10), one name for both architectures; `rouge-dev:COMMIT` is each commit's, and `rouge-dev:COMMIT-x86_64` and `rouge-dev:COMMIT-aarch64` its two images. A commit's images are pushed before its tests have run: only `latest` says they passed, and `rouge-dev:VERSION` (for example `rouge-dev:1.20261222.2787`, D194), written once every test passed, names a published build by its version.
- The installer disks, in the repository's Release `rouge-dev` (a pre-release, replaced each time `latest` moves; its title shows the version as `rouge-dev 2026-12-22.2787`, and its notes name the version, the commit and the digests): `https://github.com/rougeos/rouge/releases/download/rouge-dev/rouge-dev-ARCH.raw.zst`, with `rouge-dev-ARCH.raw.zst.sha256` beside it, `ARCH` being `x86_64` or `aarch64`. Each is a 12 GiB disk (12,884,901,888 bytes) compressed with zstd (1.80 GB for x86_64 and 1.87 GB for aarch64 in December 2026), and follows `ghcr.io/rougeos/rouge-dev:latest`.

Installing erases a whole disk, unless it is given partitions made for it (section 6). Read section 6 before you start, and keep any disk you care about disconnected while you install.

## 1. What you get

The TEST/dev image ([dev-image.md](dev-image.md)): root logged in on every console, an SSH server that takes keys only, and an account `dev` whose password is published (`rouge-dev`) and whose folder opens at every start. It is sealed with TEST keys, never the product's. Do not put anything personal on it.

## 2. What you need

- An x86_64 PC with UEFI, or a VM (section 8; on an Apple Silicon Mac, aarch64). Real aarch64 machines are not tested. A TPM 2.0 is used when the machine has one, and `rouge-install` asks for one: without it, or with it switched off, add `--without-chip`. The TEST/dev image still works then, its account included, but the machine's own area is opened with a key kept on the disk: whoever has the disk has it, and the system says so at every start ([dev-image.md](dev-image.md), "With no TPM at all"). The product image has no such mode.
- A USB stick to hold the installer: at least 12 GiB once decompressed, so a stick sold as 16 GB, all of it erased.
- Wired network, unless you install the stick's own image (section 6).
- A whole disk to install onto, of at least 24 GiB (25,769,803,776 bytes; a disk sold as "24 GB" is smaller and is refused; take 32 GB or more). (`rouge-install` asks for that much.) The computer needs 1 GiB of memory or more (it refuses under 900 MiB; an install on a 1 GiB VM succeeded). The disk is erased whole; beside another system it installs only into partitions made for it beforehand (section 6, "Into partitions made for it").

A disk image written straight onto a disk (`dd`) is not a supported install: its root stays the size of the image, and a root that small has no room for an update. Install with `rouge-install`, which makes the root the size of the disk.

## 3. Secure Boot

A PC's firmware trusts its maker's and Microsoft's keys; our TEST image is signed by neither, so with Secure Boot on the firmware refuses the stick, usually without a message. To start it, Secure Boot must be off.

Before you change a firmware setting, know how to get your current systems back. Note the settings you change, so that you can set them back.

### If Windows is on this computer, on any disk: do this first

Windows encrypts its drives by itself on many new PCs, often without a word. It then opens them only on a computer that starts as before. Changing Secure Boot, its keys or the security chip changes that, and Windows asks for a recovery key of 48 digits. **Nobody can open the drive without that key, Microsoft included.**

Do this in Windows, before you change anything in the firmware. Our stick starts only after that change, so it can warn you, but no longer prevent it.

1. **Look what is encrypted.** Open a terminal as administrator (right click on the Start button) and type `manage-bde -status`. "Fully Decrypted" on every drive: nothing to do, go on with section 4.
2. **Have the recovery key of each encrypted drive,** on paper or on another device: [account.microsoft.com/devices/recoverykey](https://account.microsoft.com/devices/recoverykey), or `manage-bde -protectors -get C:`. The key of a school's or a company's computer is with them, not on that page: ask them. A drive that has none gets one with `manage-bde -protectors -add -recoverypassword C:`. Do not go on without it.
3. **Pause the protection** of each one: `manage-bde -protectors -disable C:` (then the same with `D:` and so on).
4. **Restart into the firmware, not into Windows:** `shutdown /r /fw /t 0`. The pause of the Windows drive ends the next time that Windows starts. Do not use "Shut down" for this: it may only hibernate Windows.
5. **When all is done, start Windows once,** also if you gave up on the way. Our system starts by itself now. Choose Windows in the computer's own start menu: a key right after switching on, often F12, F11, F9 or Esc. Our list at the start shows a Windows on another disk too where the computer's own list has it, once our system starts through our loader. Until then the drive's key lies open on it, and anyone who has the computer can read it. `manage-bde -status` should then say "Protection On" for every drive; `manage-bde -protectors -enable D:` switches it on where it does not.

The security chip: never clear it while you still need a drive that Windows encrypted.

If you erase the disk that Windows is on, this is about the other disks: a drive with your files there may be encrypted too, and it may open by itself only with that Windows.

These steps are from Microsoft's documentation. We have not tried them on a PC with Windows yet.

You could instead add our TEST certificate to the firmware's list, but then the machine trusts anything that key signs, and that key is a CI secret, not a release key. Do not.

Which key signs what (D189). The x86_64 image is the image of `rouge-lab` under a second name, sealed with the long-lived TEST key (D133). The aarch64 image is sealed with throwaway TEST keys made for its one run and deleted before it is pushed: every aarch64 image has keys of its own, so under Secure Boot each update would need a new certificate, and Secure Boot is for practical purposes not available there. It also means that each aarch64 update brings a newly signed kernel, modules and boot file even when nothing else changed: about 196 MiB to download, and about 195 MiB on the root and 105 MiB on the ESP once staged (measured in task T214). Neither is ever trusted by a product machine.

## 4. Make the stick

1. Download the installer disk and its `.sha256` file (the list at the top of this page; for x86_64, `curl -LO https://github.com/rougeos/rouge/releases/download/rouge-dev/rouge-dev-x86_64.raw.zst` and the same with `.sha256`), and check it: `sha256sum -c rouge-dev-x86_64.raw.zst.sha256` (macOS: `shasum -a 256 -c`). Stop if it does not say OK.
2. Find the stick. Plug it in, then list the disks: Linux `lsblk -o NAME,SIZE,MODEL,SERIAL,TRAN,RM,MOUNTPOINTS`, macOS `diskutil list external`. The stick is the one of its size and model that appeared when you plugged it in (`TRAN` usb, `RM` 1); if in doubt, unplug it, list again, and see which one went away. Set a variable to its name, by its persistent name where there is one, and nothing else on the line:
   - Linux: `STICK=/dev/disk/by-id/usb-...` (the full name, from `ls -l /dev/disk/by-id/`), or `STICK=/dev/sdX` with the letter you found.
   - macOS: `STICK=diskN` with the number you found.
3. Check that the name is a removable disk, and unmount what is mounted from it:
   - Linux: `[ -b "$STICK" ] && [ "$(lsblk -dno RM "$STICK")" = 1 ] && echo "removable disk: go on" || echo "STOP"`. Then `lsblk -no MOUNTPOINTS "$STICK"` lists what is mounted; `sudo umount` each path it shows.
   - macOS: `diskutil info "$STICK" | grep -E 'Device Location|Removable Media'` must say External and Removable; then `diskutil unmountDisk "$STICK"`.
4. Write the image, checking that both steps succeed:
   - Linux (bash): `set -o pipefail; zstd -d -c rouge-dev-x86_64.raw.zst | sudo dd of="$STICK" bs=4M conv=fsync,nocreat status=progress`. `conv=nocreat` makes `dd` fail instead of creating a file when the name is not there; with `pipefail` the pipeline's status is that of both commands.
   - macOS: `zstd -d rouge-dev-x86_64.raw.zst -o rouge-dev.raw`, then `[ -c "/dev/r$STICK" ] && sudo dd if=rouge-dev.raw of="/dev/r$STICK" bs=4m`, then `sync`. Do not eject it yet if you want a key on it (step 5); otherwise `diskutil eject "$STICK"`.
   - Windows: decompress it, then use a disk writer that writes a raw image to a whole disk.
5. Put your SSH public key on the stick's ESP (its first partition, label `EFI-SYSTEM`) at `loader/credentials/rouge.dev.authorized_keys.cred`, one key a line. This is the simple way to have a key on the stick: the stick's system then accepts it over SSH, and the same file is what you give to `--ssh-key` in section 6. You can leave it out and use only the console, where root is logged in; section 6 says what the installed machine is then.
   - Linux: `sudo mount "${STICK}1" /mnt` (`${STICK}p1` for a name that ends in a digit), `sudo mkdir -p /mnt/loader/credentials`, `sudo cp ~/.ssh/id_ed25519.pub /mnt/loader/credentials/rouge.dev.authorized_keys.cred`, `sudo umount /mnt`.
   - macOS: the partition is not mounted by itself. `diskutil mount "${STICK}s1"`, `mkdir -p /Volumes/EFI-SYSTEM/loader/credentials`, `cp ~/.ssh/id_ed25519.pub /Volumes/EFI-SYSTEM/loader/credentials/rouge.dev.authorized_keys.cred`, then `diskutil eject "$STICK"`. These macOS commands were not run by us on a stick; on the disk file itself (for the VM of section 8), `hdiutil attach -imagekey diskimage-class=CRawDiskImage rouge-dev.raw` mounts the same partition, and that was run.

## 5. Start from the stick

Plug in the stick and the network cable, and choose the stick in the firmware's boot menu (a key at power-on: F12, F11, F8 or Esc on most PCs). The console logs in as root and shows the SSH host key. From another machine: `ssh root@ADDRESS`; the address is printed by `ip -4 -br addr` on the console.

## 6. Install

Find the disk to erase, with its serial number:

```
lsblk -o NAME,SIZE,MODEL,SERIAL,TRAN,FSTYPE,LABEL,MOUNTPOINTS
```

Check the serial against the disk's label or the firmware's list if two disks look alike, or disconnect the ones you keep. Then, with `DISK` replaced by that disk's name:

```
rouge-install --follow ghcr.io/rougeos/rouge-dev:latest --ssh-key /root/my-key.pub /dev/DISK
```

About the key file: on the stick's system the file from section 4, step 5 is at `/boot/loader/credentials/rouge.dev.authorized_keys.cred`; copy it (`cp /boot/loader/credentials/rouge.dev.authorized_keys.cred /root/my-key.pub`) and give the copy. `--ssh-key` may be left out. The installed machine then has no key: nothing can reach it over SSH, the account `dev` is not made (it is made only on a machine given a key, [dev-image.md](dev-image.md)), and you have root on its console and nothing else. A key can be added later, in the same file on the installed disk's ESP.

- `--follow NAME`: the image the installed machine updates from: `ghcr.io/rougeos/rouge-dev:latest`, the same name on both architectures (the list at the top of this page). The lab's machines follow it too; `ghcr.io/rougeos/rouge-lab` holds the lab's x86_64 builds, one tag a commit, for trying one by hand.
- Without `--from-self`, the image is pulled from `--follow` (or from `--from NAME`). Before anything is written, the name is resolved once to one digest (the image for this machine's architecture), and that image is checked to be a bootc image for this architecture; the digest is shown at the question, and the image is then copied by that digest, not by its name. `--from-self` installs the stick's own image without the network; the machine still follows `--follow` for its updates.
- `--ssh-key FILE`: a file of public keys, one a line (`type key [comment]`); give `--ssh-key` again for each further file. Each file must be a regular file of at most 64 KiB (a larger one is refused, never cut) and UTF-8 text, and each line a whole key whose type is the word before it; a line with options, a private key, or a key cut short is refused. They are read once, before the question, and written to the new disk's ESP: the installed machine's root accepts them over SSH, and the account `dev` is made and signed in at its first start ([dev-image.md](dev-image.md)). Copy your public key to the stick first (for example with `scp`).
- `--swap GIB`: a swap partition of that many GiB at the end of the disk, of our own partition type, never the standard swap type. It is given no contents and nothing uses it yet. The smallest disk grows by the same amount. Without it (D426), a disk of at least 120 x 10^9 bytes gets as much swap as the computer's memory, rounded up to a whole GiB, at least 8 and at most 32; a smaller disk gets none. The installer's service chooses the same way.
- `--without-chip`: install on a machine with no security chip (section 2). It skips only that check: a chip that is there and does not work is still refused.
- `--proxy URL`: an HTTP proxy for the registry (`http://host:port`). Nothing is taken from the environment: the programs it runs get a fixed `PATH` and nothing else of yours.

What `rouge-install` checks, before anything is written:

- The disk is a plain physical disk: a whole disk, attached to a device (not built by the kernel from other devices), of a known kind (`sd`, `vd`, `nvme`, `mmcblk`). Device mapper, software RAID and LVM volumes, loop, zram and network block devices, optical drives and an eMMC's boot areas are refused, by name and by kind, with the reason.
- Its logical sectors are 512 or 4096 bytes.
- It is not write-protected.
- It is not the disk the system runs from (if that cannot be told, it refuses).
- Nothing holds the disk or its partitions: it asks the kernel by opening each exclusively, and also refuses a mounted file system (in any mount namespace it can see), swap, device mapper, a loop device, a device of a mounted btrfs.
- No partition is a member of a storage set (LVM, RAID, LUKS, any `*_member` type, a btrfs of several devices). Signatures that contradict each other, as a cut installation can leave them, do not refuse the disk: they are listed, checked for storage sets like the others, and erased. A disk that cannot be read at all is refused. If udev or the partition listing cannot describe the disk, it is refused: nobody is asked to confirm a disk that could not be described.
- The disk is at least 24 GiB (plus the swap asked for).
- The security chip does what the installed machine will ask of it: the machine area's own keeper gets a key from it, twice and the same, with a label of this check's own (the key is thrown away). On a hardware variant that brings a keeper of its own ([hardware-variant.md](hardware-variant.md)), that keeper is asked first, by the rule every start goes by, and the chip only where it says that it is not on this computer. Not asked where there is none and `--without-chip` was given. A chip that another system set up so that it cannot is refused: clear it in the firmware's settings, once you have the recovery key of every system you keep on this computer, since clearing it can lock them out of their files. While a drive that Windows encrypted is in the computer, on whichever disk, the command does not advise that.
- No drive that Windows encrypted, on a disk that stays, has its protection on (below, "Windows on another disk").
- Every program the run needs is there (each is then called by its absolute path).
- The image: as above.

It then shows the disk's model, size, serial, WWN, persistent names and partitions, the image and its digest, and asks you to type the disk's name. Anything else stops it with nothing written. It runs only at a terminal.

After the answer it describes the disk again, whole, and stops if anything differs from what it showed. From then on the disk is followed by its kernel sequence number, a number the kernel never gives another disk while the system runs: every write goes through that number, and if the disk is unplugged or replaced, it stops. It lays the disk out as ours (a 1 GiB ESP, one btrfs partition that fills the disk, and the swap partition when asked for). The new table is the first thing written, with the root partition named `rouge-incomplete` and typed as plain Linux data, which no system takes for its root; then what is left of a file system on the disk itself is wiped, and a disk that takes a discard is told, partition by partition, that the old contents are no longer needed; what it does with them then is its own (where a discard does not end and cannot be stopped, the installation fails and says so). It copies the image onto it, checks that the copy has the digest shown (for `--from-self`, the composefs digest of the stick's own system, checked after the install) and installs it with the stick's own bootc, which reads the image as data. bootc runs as process 1 of a PID namespace of its own, so that the copies it makes of the layers (as large as the largest layer) go to the target disk like the rest and not into the computer's memory. It checks the new partition table again at the end, and gives the root partition its real type and the name `root` in one last write, after everything before it is on the disk: the file systems are asked for write errors and the ESP's files are read back from the disk first. Ctrl-C, and the other signals that stop a program, are held from the first write until the last one (that write, after every mount is gone), then acted on. So if your SSH connection drops during the install, it goes on to the end: each step and the last line (`Installed on ...`, or `FAILED` with what the disk holds) are also written to the stick's journal, where you read them after connecting again with `journalctl -t rouge-install` (the journal of the stick lasts until it is restarted). In an aarch64 VM on a Mac this took 148 s from the stick's own image onto a 24 GiB USB disk.

Once the image is installed, it gives the new partition's metadata its room, with the program that the installed machine also runs at each start ([os/metadata-room](../metadata-room/README.md)), and says one line about it. That takes a few seconds, up to some minutes on a large or slow disk, so that the first start does not wait for it. A disk that has not the room for it is not installed, and the installation says so; where the program fails in another way, a start tries again.

### Windows on another disk (task T2185)

The command and the installer's service look for drives that Windows encrypted (BitLocker) on every disk of the computer. They read the drive's own header, without a key, and mount nothing. What they find on a disk that stays:

| The drive | What happens |
| --- | --- |
| its protection is on | stops, and says what to do in Windows first (section 3) |
| on, and it has no recovery key | the same, that nobody could open the drive, and how to make a key first |
| its header is damaged, or the disk cannot be read | the same: it cannot tell |
| its protection is paused, or was never switched on | goes on; the last line of every ending is to start Windows once, when nothing was installed too |
| opened by a password that a person types | goes on: our change does not touch that. It stops where a way to open the drive that we do not know is listed beside the password |

- **A drive that belongs to another computer,** in a USB case say, stops it too: unplug it and begin again. For this computer's own Windows that is no way out. It meets the changed settings when its disk is back.
- **Every drive counts.** With C: paused and D: beside it still on, the installation stops for D:, and the last line still says to start Windows once, for C:.
- **A person can go on all the same,** with the recovery key at hand or when nothing on that drive is needed. The command asks for a `yes` for each disk, by its name.
- **The disks are looked at again right before the first write.** If one came since the question, or changed, so that there would be more to ask, the installation stops with nothing written: begin again. A disk that was taken away stops nothing.
- **On the disk that is erased** a Windows drive stops nothing: the question about that disk says what is on it.
- **The person changes the start-up keys' settings in the firmware** before the stick starts (Secure Boot off, or setup mode), so for that drive the stick's word comes late. Section 3 is the real protection.
- **Not found,** so have the recovery keys at hand whatever the installer says:
  - a drive whose header is gone: its very first sector, or the table that says where it begins
  - drives inside a RAID or a storage pool of Windows', and disks that the firmware hides from us (Intel's RAID mode)
  - drives that encrypt themselves, with Windows holding the key: they look like ordinary ones
- The header is read as Windows 7 and later write it; older ones count as "cannot tell".

### Into partitions made for it (task T1876)

The command can also install beside another system, into partitions that were made for it, and leave everything else on the disk as it is. Only the command does this, not the installer's screens, and it makes no room itself: another tool shrinks what is there and makes the partitions.

```
rouge-install --follow NAME --into-esp ID --into-root ID [--into-swap ID] /dev/DISK
```

Each `ID` is the partition's unique id (`lsblk -o NAME,SIZE,PARTTYPENAME,PARTUUID`), looked up in the table of the disk named. The question lists the partitions given, each with what becomes of it, then what else the disk holds and keeps. It asks for the root partition's name (`nvme0n1p6`), not the disk's.

| Given | What it must be | What is done to it |
| --- | --- | --- |
| `--into-esp` | an EFI system partition: empty, or FAT32 with 512 MiB free. Best made 1 GiB, as on a disk of our own | an empty one gets its file system; on one with files, ours are added |
| `--into-root` | our root type for this computer's architecture, at least 23 GiB, empty | erased |
| `--into-swap` | our own swap type (never the standard one), empty | nothing now. A later version of the system will use it, and writes over whatever it holds then |

Nothing outside them is written: not the partition table, not a name, not a discard. `--swap` is refused with them.

**The partitions are the ones you mean.** The table is read from the disk (GPT only), and the kernel must know the same partitions, each with the same number, start and size; no two may overlap or have one id. After a change to the table that the kernel has not taken over, restart the computer first. The question shows where on the disk each given partition is. That is checked again before the first write and before each later use, with each one's number, size, id and type.

**Files on the start-up partition stay.** They are listed before anything is removed, and the installation fails if one differs at the end. What an earlier installation of ours left there is replaced: what is in `loader`, `EFI/systemd`, `EFI/rouge` and `EFI/Linux/bootc`, and the files `EFI/BOOT/BOOTX64.EFI` or `BOOTAA64.EFI` and `EFI/Linux/rouge-cannot-start.efi`.

Other systems use the same tools and the same folders. So each file there has to be known for ours, by a name that we, `bootc` or `bootctl` give and by what is in it, and one that is not refuses the partition and is named:

| File | Ours when |
| --- | --- |
| a boot image in `EFI/Linux/bootc` | its `os-release` says that it is this system |
| the [screen of a computer that cannot start](cannot-start.md) | it says so |
| an entry of the loader | it has the name that `bootc` gives, and names one of those images |
| the boot loader, in both its places | it is systemd's and signed by who signed one of those images or the installing system's own |
| what `bootctl` makes alike for everybody (`loader.conf` without a setting, `entries.srel`, the random seed) | one of those images is there |
| our own small files (`EFI/rouge`, `loader/rouge/setup.json`, the installer's SSH keys) | by their names |

A boot image of another system in `EFI/Linux`, or a file by the name of that folder, refuses too, whatever else is there: our loader would list it.

FAT also finds a file by a short name, which the list of its folder does not show. Where one of our paths leads to a file or folder with another name, the partition is refused: it is somebody else's. So it is where one of our names is there twice, which FAT's own check does not mind.

After a cut, what is there can be a piece. The root says that an installation was under way: it names the start-up partition before anything is installed there. Then a file by one of those names may also be empty or broken, and may have the name that `bootc` and `bootctl` use until it is whole. A file of somebody else's refuses all the same.

The question lists every path that is replaced, nothing is removed before the answer, and the free room is counted as if it were gone. Right before anything is removed each file is looked at again by the same rule, and one that is not ours ends the installation with nothing removed. Where the root does not say that an installation was cut, the question says that a system that starts from there no longer does, and to stop if one is still in use.

A computer's own boot pieces, such as `m1n1` on a Mac, are not among those places: they stay, whoever wrote them.

**Have a copy of what is on that start-up partition.** FAT has no journal: if the power goes in the seconds when it is written, files that were there can be damaged too, whoever writes. The installer keeps those moments short (each step is on the disk before the next) and looks at the file system before it writes, without changing it.

**Its file system must be in order.** The check (`fsck.vfat -n`, which writes nothing) may say three things that concern no file. Every other sentence refuses the partition, also one that would harm nothing, and also where the check itself ends as if all were well:

- the mark that the partition was not unmounted
- a wrong number of free clusters, which is a hint that Linux counts anew
- a label that differs between its two places, that is empty, or that is not valid. Windows writes a new label to one of the two alone

The same rule holds for each FAT partition that we write to, here and on the installed computer (`fat_damage` in `os/files/update/rouge_signer.py`).

**A damaged partition of our boot images** is never repaired by the installer, and never made anew by itself, also where a cut of our own did the damage: a damaged file system may not show all that it holds.

- Where others' files are seen on it, it is refused, and a person repairs it first (`fsck.vfat -a`).
- Where none are seen, the command asks about it as about contents that nothing recognises ("An empty partition", below): only the typed words that name it give it a new file system. The question says that a repair may keep what is there.

If the power goes while an empty one is given its file system, the next run asks about what is there in the same way.

**Beside Windows: `--into-boot ID`** (task T1619). **This has never run beside a real Windows,** nor on a real computer's firmware: all of it was tried with virtual machines and stand-ins for Windows' files. It is for tests and is offered to nobody before it was seen there. There is also no way yet to take our system off such a disk again.

Windows makes its start-up partition 100 MB, which has no room for our boot images, and a disk should have one start-up partition. So the images get a boot partition of their own, and the start-up partition stays the other system's.

| Given | What it must be | What is done to it |
| --- | --- | --- |
| `--into-esp` | the other system's EFI system partition: FAT32 with 5 MiB free, in order as above, no file in `EFI/systemd`, `EFI/Linux` or `loader`, and none in `EFI/ROUGE` but our loader | one file is added or replaced, our boot loader: `EFI/ROUGE/BOOTX64.EFI` (`BOOTAA64.EFI`) |
| `--into-boot` | an extended boot partition (XBOOTLDR): empty, or FAT32 with 512 MiB free. Best made 1 GiB | as `--into-esp` above: the boot images, their entries and the screen of a computer that cannot start |

**The rule: one file, in a folder of our own.** On that start-up partition nothing of ours writes, replaces or deletes a file outside `EFI/ROUGE`, and nothing of ours repairs its file system. In the folder there is our boot loader, and until that is whole the same with `.NEW`. Those names are short and in capitals, because FAT keeps a longer name in several pieces, and a cut can leave a file with some of them.

Only those two names are ever replaced or removed there.

**In the installer** a file by them is ours by what is in it, never because an installation of ours was cut there:

- by the first name, when it is signed by who signed the installing system's own loader or our boot images on the boot partition
- by the second (`.NEW`) also when it is empty, or the beginning of the loader that this installation would write: that is what a cut leaves
- Anything else there, any other file or folder in `EFI/ROUGE`, and a file where it or `EFI` should be a folder refuses before the first write, and again right before our loader comes. The refusal names the file. If nobody needs it, a person deletes it in the system that uses the partition, and tries again (in Windows `mountvol S: /s` gives it a letter, as below).
- A cut of our own can leave such a file too: `.NEW` with its whole length and not all of its contents. It has no signature and is no beginning of ours, so a person decides.

**On the installed computer** a file by those two names in `EFI/ROUGE` is taken for ours, whoever wrote it.

What the installer does beside that:

- `bootctl` never writes there. `bootctl install` and `bootctl update` also write the fallback file (`EFI/BOOT/BOOTX64.EFI`), which the firmware starts when it has lost its list and which is Windows' own.
- `bootc install` calls `bootctl`. With `--into-boot` the installer puts ours over it first (`/usr/libexec/rouge/into-boot/bootctl`, a bind mount that only the installer and what it starts can see); where that fails nothing has been written yet. Ours takes exactly the call that bootc 1.17.6 makes, once, keeps the image's signed loader for the installer, and writes nothing on the partition.
- The installer adds the loader itself, as the last thing before the system gets its name.
- Every file there is compared with a list made right before `bootc` starts. The installation fails if one differs, if anything but our loader has come, or if that is not the image's. The promise is each file's bytes and name; the date on which a file was last read, which FAT keeps too, is not looked at.
- Our loader has no settings there (`loader/loader.conf`): without that file it does what `bootctl`'s own, which holds only comments, tells it.
- On the firmware's list only our own entry is written, at the very end ("The computer's start list", below).

**Its file system is looked at three times**, by the rule above: before the question, right before our loader is written, and once it is. Damage refuses, in our folder too, and is never repaired by us: the system that uses the partition has to check it, in Windows with the three commands below. No refusal ever says to make this partition anew.

**After a power cut** there can only be our loader in `EFI/ROUGE`, whole or in part. The next run leaves it until its own is at hand, after everything else is installed. Then it removes what is there and writes its own. A cut in the seconds between leaves no loader of ours there, and nothing is lost by it: the system that it started was erased when that run began.

**On the installed computer** the boot partition is at `/boot` and the start-up partition at `/efi` (systemd's own rule). `/efi` is mounted read-only, so that a start of ours changes no bit of it, not even FAT's mark that it is in use. One program opens it, for our loader alone (`/usr/libexec/rouge/shared-efi`), one at a time:

- where our loader there is of an older version than this system's, or is missing in our folder. `systemd-boot-update.service` runs it instead of `bootctl`. The same version built or signed anew opens nothing. One whose version cannot be read is left, and the service fails. So it does where a folder or a file there cannot be read, where one of our names is not a file, or where one leads to something with another name or is there twice (as above).
- where our loader's signing key was withdrawn (`rouge-update keys`): the running system's loader then goes there, whatever its version. That runs in a unit of its own, also when a person gives the command.

What a cut left under the second name opens nothing by itself: it goes when the partition is next opened for one of these two.

A computer that has such a partition and could not mount it is told so: `bootctl` never runs in its place.

The new one is whole on the disk under its second name first. Then the two exchange their names, and only when that is on the disk is the one before removed. So wherever the program is stopped, and at any cut, our loader is there whole, the older or the newer. Where the first name is missing and the second is a whole loader of ours, that one gets the first name before anything is written. Where the second cannot be read it may be whole: that is said, and nothing is written or removed.

Without room for the new one beside the older, the partition is not opened, and that is said at each start.

Before it opens the partition it looks at the file system by the installer's rule. Anything that this does not let pass is damage: it is said at each start, nothing is written, and the loader that is there stays, until the other system has checked the drive.

- A cut can leave such damage in our own folder: a copy that was not finished, or both names on the same content. To write there, or to remove one of the two, could free what another file holds.
- Until then a withdrawn key stays in use too, since the loader there still needs it.
- **What a person does then:** in Windows, in a terminal opened as administrator, `mountvol S: /s` gives this partition a letter (any that is free), `chkdsk S: /f` repairs it, and `mountvol S: /d` takes the letter away again.
- Windows may not do that by itself. Microsoft writes that every volume with the mark is checked when the computer starts ([chkntfs](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/chkntfs)), but also that this check runs on NTFS alone ([autochk](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/autochk)), and nothing of a volume without a letter. This one is FAT32 and has none.

It shuts the partition again at once, also when it is stopped. If that fails it is said. If it is killed, its unit shuts the partition (`ExecStopPost=`). Before a key is withdrawn the partition is seen to be read-only, whoever had opened it.

No random seed for the loader is kept there, also in a start where the partition is mounted late. And where our own boot partition cannot be mounted, `bootctl` names the other system's as the place for our boot images: then nothing is written, and an update is refused.

**At a start** systemd checks each start-up partition before it is mounted, and repairs what it finds (`fsck.vfat -a`). Ours at `/boot` is checked so on every computer. The other system's at `/efi` is passed over, so not even the mark that it was not unmounted is taken away there. It is told by what systemd is about to mount at `/efi`, read from that mount's unit file, not by a name or a number (`/usr/libexec/rouge/check-partition`). Where the file does not say it, or a name in it cannot be followed to its device, a partition that could be the other system's is not repaired in that start.

**Starting Windows from our list** (task T2351). The loader lists the Windows whose start-up program lies on the partition that the loader came from, by itself, and a Windows on another disk by the firmware's list (below). Chosen there, or as what starts by default (`auto-windows`), the loader notes Windows' entry as the firmware's next start and restarts the computer. So Windows never starts through our loader.

- It does so whether or not Windows' drive is encrypted. Windows binds its key to how it was started, so the start has to be the same before and after its encryption is turned on.
- That is one patch of ours to systemd-boot, which has it as a setting, off, for encrypted drives only (`os/patches/systemd`). A setting would need a file on the shared partition. So the loader is our own build (`rouge/start-up-loader.bst`), the same one on every computer.
- Its version is systemd's with a number of ours, `261.6-2`: newer than `261.6`, older than `261.7`. The first start of a system that brings a newer loader is still made by the one of before, and puts the new one in its place. It is in use from the start after that, beside Windows too. After going back to an older version of the system the newer loader stays, unless a signing key is withdrawn there.
- The firmware's entry for it is known by its path: `\EFI\Microsoft\Boot\bootmgfw.efi` on the partition that the loader lies on. So where Windows lies on two disks, each disk's loader starts the one beside it, whatever the entries are called, and the installer does not refuse such a computer. An entry that is not active is passed over.
- Where the firmware lists no such entry, or does not take the note, nothing is started. A sentence says so for ten seconds, or until a key is pressed, and the list is shown.
- Where a Windows is in the list, the list is shown for five seconds, unless a person has set the seconds. 0 seconds and a hidden list count as not set.
- **A person's choice in Settings** (which system starts by itself, and the seconds, 1 to 60) is the call `com.rougeos.StartChoice` ([the service](../services/idle-guard/README.md)). It is written by `rouge-update`, as `LoaderEntryDefault` and `LoaderConfigTimeout`. Ours is chosen by removing the names, so it is always the newest version. A version on trial, or one that waits, still goes before a Windows chosen so at a restart; after switching off, or where a start was asked for once, the person's choice starts.
- **A Windows on another disk** (T2493) is listed where the firmware's list has an active entry for `\EFI\Microsoft\Boot\bootmgfw.efi` on a partition that is there at this start and still holds that file. The loader asks anew at every start and keeps nothing, so a disk that is taken out leaves no row, and one that comes back is listed again. It is started in the same way as one beside our system. Nothing is written to that disk.
  - The firmware writes that entry, when Windows is installed or repaired. Where it has lost it, there is no row.
  - A further Windows is named "(another disk)", and its id is `auto-windows-` and 8 hex digits of its partition's GUID. The update's rules for "Windows starts by default" hold for each of them.
  - Not known yet: whether firmware with a fast start makes a second disk readable to a loader. Where it does not, there is no row.
  - Checked in every full run, with the image's own x86_64 loader, by `os/tests/loader-disks.py` in a virtual machine with two disks, without Secure Boot.
- Not known yet: how real firmware takes it, with one Windows or with two. All of this was tried with virtual firmware and stand-ins for Windows.

**An empty partition** is one in which no file system or other signature is recognised and which holds nothing but zeros where it was looked at (its first and last MiB and 64 places between). What holds something that nothing recognised can be somebody's: an encrypted drive looks like that. So it refuses.

On a terminal the command asks about such a partition, and about a damaged one of our boot images, by itself: the question names it by its size and place and says that everything in it will be lost, and only those words typed back go on (`lose 23.0 GiB at 1.8 GiB`). No option gives that answer, so a run without a person refuses. Space that was used before, such as room that another system's partition gave up, is asked about in the same way, since its old bytes are still there.

A root that an installation of ours was erasing when the power went is asked about too: for a few seconds nothing on it says whose it is. An unfinished root that says so itself is not asked about, and the question before the installation says that whatever was put there since is lost too.

**What says that it did not finish.** The root has its real type from the start, so the table cannot say it, as it does on a whole disk. The file system says it: its label is `rouge-incomplete` and the system is in the subvolume `@os-unfinished`. The signed start asks for `@os`, so nothing starts. The last two writes are, in this order, the subvolume's name `@os`, then the label `root`. An installation is unfinished when the label says so and there is no `@os` in the file system's own top, whichever subvolume it mounts by itself: the same command then installs again. With an `@os` it is a whole system, whatever the label, and is refused, since people may have used it. So is one that cannot be read. The command offers no way to clear a whole one: make the partition anew with the tool that made it.

**What a cut means for the other system.** It starts as before: the installation changes neither its files nor, until it is whole, the firmware's list of what to start. Only a person who picks our half-installed system in the firmware's menu meets it: that start fails, and after a few tries a [screen](cannot-start.md) says that the installation did not finish. The words for that go just before the system gets its name, so a finished one never says it; a cut in the seconds between the two leaves an unfinished one whose screen says only that the computer could not start.

When a root is erased its mark goes first, so a cut leaves either an unfinished installation or a root in which nothing is recognised. The same command takes the first by itself, and asks about the second. If the very last write cannot be confirmed, the command looks at what the disk says, and tells you that the system is installed, that it is not, or that it is not known; then start the computer from the disk, and only if this system does not start, run the command again.

A root or start-up partition that the table marks "no automatic mount" (bit 63) or "read-only" (bit 60) is refused: the system could not start or update from it. So is a root on a disk that is itself part of a set (RAID, LVM), and one device of a btrfs of several.

**What the disk may not hold besides.** Our system finds its partitions by their type, on the disk it started from, and so does systemd at each start. So these are refused, wherever on the disk they are (T1619 has to lift some for a PC with another Linux):

| Type | Why |
| --- | --- |
| a second EFI system partition | at the installation, `bootc` writes to the first one the disk lists, which may not be the one given (an update takes the one the computer started from) |
| another root partition of this architecture | the start takes the one whose name sorts last as a version, which may be the other |
| an extended boot partition (XBOOTLDR), but the one given with `--into-boot` | the installation and systemd would take it for ours: our boot files would go there, and it would be mounted at `/boot` |
| a standard Linux swap partition | systemd would swap to it, over what a hibernated system keeps there |
| another swap partition of our own type | our system would swap to it, over what another one like it keeps there |
| a partition for `/srv` | systemd would mount it, and what we write in `/srv` would land in it |
| a partition for `/var/tmp` | the same, for `/var/tmp` |

Two types are not on the list:

- `/home`: our `/home` is in memory, mounted by a unit of our own (`rouge-data-mounts`), which goes before the one systemd would make. The other system's is never mounted. The test's disk holds one.
- `/var`: systemd takes one only when its id was derived from this machine's own id, which another system's is not; and ours is in memory too.

The keeper of a hardware variant may need a folder of its own on the stick (`/var/lib/rouge/machine/keeper/NAME`): the chip check makes it, in the stick's memory. It is the folder that every start gives the keeper, and not one of the check's own, since a keeper may refuse another than its kernel driver was loaded with.

Every refusal and failure is one sentence that says what happened and what to do; what another program said is in the journal (`journalctl -t rouge-install`).

If it stops before the end, or the power goes, the disk is either as it was (the new table not written yet) or its root partition is still named `rouge-incomplete`, and then nothing on the disk starts our system. Inside the first write itself, a cut can also leave a disk that says nothing: run the command again there too. Once that write has begun, count the earlier contents as lost. Look the disk up again first (`lsblk -o NAME,SIZE,MODEL,SERIAL`): with more than one in the computer, the kernel can give them each other's names (`nvme0n1`, `nvme1n1`) at another start. Then run the same command for it: it says that an installation on this disk did not finish, asks for the disk's name as before and installs from the beginning. There is no going on from the middle. A disk is taken for an unfinished one only when its whole table is the one an installation writes.

What it does not check:

- A signature only where the stick's own containers policy asks one: on the TEST/dev image, of what comes from `ghcr.io/rougeos/rouge-dev` (T1546, [ci.md](ci.md)). An image from a registry is asked of that policy before the question, without copying it (T1783), so one it refuses leaves the disk as it was; the copy, after the erase, applies it again. For any other name, and besides that signature, what protects you is the registry's TLS (the name's host), the digest you were shown, and, with Secure Boot on, the firmware's check of the signed kernel image when it starts; on the TEST/dev image that signature is by TEST keys.
- Between the second description and the end of the erasing (a few seconds), another program running as root on the stick could act on the same disk. That is outside what this command defends against: nothing else should be using the disk, and on the stick nothing else is. The same holds for the whole of an installation into given partitions, if another program changes the disk's table meanwhile. Two installations never run at once on one computer: the second says so and ends.

The digest at the question is the one the name holds at that moment. `latest` moves with every build of `main` that passed its tests, several times on a working day, so it can be newer than the stick you wrote and than the Release's notes you read earlier: that is expected; the Release's notes are replaced with the new digests a few minutes after the name moves.

Then `poweroff`, remove the stick, and start the machine.

The machine starts to the sign-in screen, or, with no developer's key on it, to the first start's setup. To see the desktop: sign in, or as root over SSH `rouge-session start dev`. It starts our compositor on the machine's screen for the account `dev`, with what the desktop has so far; `rouge-session stop dev` ends it ([dev-image.md](dev-image.md), "The test account").

## The computer's start list (task T2624)

The firmware starts what its list says (`Boot####` and `BootOrder`). Once an installation is whole, and before any start-up key is written, the installer writes our entry there and puts it first, so that our system starts by itself and its loader shows both (D463). `bootc` calls `bootctl` with `--no-variables`, and `bootctl` cannot write the list without writing files too, so the installer writes the two variables itself.

| Installed on | The entry starts |
| --- | --- |
| a whole disk, or into partitions with a start-up partition of ours | `\EFI\systemd\systemd-bootx64.efi` (`aa64`) there |
| beside Windows (`--into-boot`) | `\EFI\ROUGE\BOOTX64.EFI` (`BOOTAA64.EFI`) on the other system's start-up partition |

- The entry is called `Rouge` and names the partition by its id, so it holds where a disk changes its place.
- **No other entry is changed, removed or renumbered.** The others keep their order behind ours. The firmware's one-time choice (`BootNext`) is not touched.
- An installation again on the same partition keeps one entry: one for the same partition and file is taken and written anew. A whole disk installed again gets new partition ids, so the old entry stays in the list and starts nothing.
- It comes before the keys because beside another system's start-up partition nothing else leads to ours: after a cut between two writes of the keys, both systems still start.
- **A cut** before this step leaves the list as it was. The entry's variable is written first and the order then, each read back: a cut between the two leaves the old order, and an entry that no order names, which the next run takes again.
- **Where the list cannot be written** (no room, read-only, no variables, or a value that does not read back), the installation is a success all the same. The command and the installer's screen say that the person has to pick Rouge in the computer's own start menu. The journal says why.
- A Mac with Apple's own processor is left alone: it starts in its own way.

A computer with an old firmware may rewrite its list by itself, or an update of Windows may put Windows first again. Nothing of ours looks at the list after the installation. Not seen on a real computer's firmware.

## The stick's mode and the installer's service (task T1561, TEST only so far)

Started with `rouge.installer=1 systemd.unit=rouge-stick.target noresume systemd.swap=0` on the kernel's command line, the TEST image is a stick and not a computer to use:

- Only what `/usr/lib/rouge/installer/may-run` names is started: no console sign-in, no SSH, no account service, no machine area, no updater, no network. A generator masks every other unit file of the image, under its name and every alias, so that nothing starts it: not a target, a udev rule, another unit or the message bus.
- udevd and the kernel do not put RAID, LVM or other sets of disks together, so that a stranger's disks are looked at and never started.
- The screen on the first terminal is our compositor with one program, `/usr/libexec/rouge-installer/program`, as `rouge-setup` with `ROUGE_SETUP=stick`, nobody signed in (`rouge-setup-screen.service`, T2512). Kit's pages are not in the image yet: the TEST image has a stand-in that fills the screen with one colour and writes to the journal what `Watch` and `Probe` answer (`os/files/test-installer-screen-standin`). See "The stick's screen" below.
- Stopping the service stops an installation between two of its steps: it unmounts, the disk stays unfinished and the run is told as failed. From the last steps on (the disk whole but for its last write) the stop waits.
- The service `rouge-installer` answers `com.rougeos.Installer` (`/usr/share/rouge/installer/`) on `/run/rouge-installer/installer`, to the screens' user `rouge-setup` alone: `Probe`, `Plan`, `Start`, `Watch`, `Restart`. Nothing that crosses it is a path, an image name, a key or an option. The system it installs is the stick's own, or the one for Nvidia cards that the stick holds beside it (below).

### The stick's screen

- **Its session** is of the class `user-light`: it has the seat and its devices, and no user service manager, which would start units of its own beside the list. The compositor is told the class `greeter`, by which it knows a session of nobody.
- **The program ends:** the compositor starts it again. It asks `Watch` first and joins what runs; it never sends `Start` again.
- **The compositor ends:** the unit starts it again. An installation that runs goes on: it is the service's. The unit has `RestartMode=direct`, without which one end would already start the text below.
- **The screen cannot be shown** (no picture within 60 s, or the compositor keeps ending, 5 times in 600 s): `rouge-setup-screen-failed.service` says on terminal 1 that nothing was changed, or that an installation runs and, when it has ended, how it ended. It asks the installer's service and says nothing that the service did not. A TEST image shows the screen's last journal lines below; for those alone the unit has `SupplementaryGroups=systemd-journal`, which a product, having no such lines, must not get.
- **Least memory with the screen on** (to be measured, task T2512; the 900 MiB above were measured without screens). The same steps as on 2026-12-25: the TEST stick under Secure Boot in a virtual machine of 1 GiB, an empty disk, `Probe`, `Plan`, `Start`, to `installed`. Here with the screen up all the while, `MemAvailable` read every second, `MemoryPeak` of `rouge-setup-screen.service` read at the end, and `dmesg` searched for a process ended for memory. It holds when the installation ends installed with none. The stand-in's figure is only a floor: the figure that decides the refusal is taken with Kit's program.
- **Not covered:** a program that shows a picture and then ends again and again. The compositor starts it again for good, and no text is written.

**The mode fails closed.** `rouge-stick-generator` (a few lines of shell, which look at the command line and do nothing else on every other start) first writes a `rouge-stick.target` that only says the stick cannot start and switches the computer off, makes `emergency.target` and `rescue.target` lead to the same, and masks every shell and sign-in. Its Python half (`rouge-stick-mask`) masks the rest and, as its last act, removes that target. If it fails in any way, the closed one stays.

What the image's generators make on a stick (they run at the same time as ours, so their output is not read; what must not run is masked by name):

| Generator | On a stick |
| --- | --- |
| `rouge-data-mounts` | the users' and machine's subvolumes: masked |
| `systemd-gpt-auto-generator` | looks only at the disk the system runs from: the stick's ESP at `/boot` (kept) |
| `systemd-fstab-generator` | `/` and `/var` in memory; the image's `/etc/fstab` names no disk |
| `systemd-getty-generator` | a sign-in on the serial console: masked |
| `systemd-hibernate-resume-generator` | in the initramfs only; it would resume from a swap the firmware names, on any disk: `noresume` on the stick's command line |
| `bootc-systemd-generator` | bootc's own preparations of `/etc` and users |
| `zram` swap, set up by its unit | memory only |
| `cryptsetup`, `veritysetup`, `integritysetup` | nothing (no table, no argument); their units are masked |
| `bless-boot`, `tpm2`, `ssh`, `rc-local` | masked (ssh's and imds's generators are masked in the image already) |
| `debug`, `run`, `import`, `factory-reset`, `system-update`, `podman`, `ostree` | nothing without an argument, a credential or a file the image does not have |

**The stick itself** is the image's disk with a second signed boot image in place of its own: the same kernel, initramfs and root (one composefs digest), with `rouge.installer=1 systemd.unit=rouge-stick.target noresume systemd.swap=0 rd.md=0 rd.lvm=0` (`os/files/test-install/installer/stick-kargs`) after the image's own options. `SEAL_STICK=1` with `os/tools/seal-image` writes it (`SEAL_OUT/stick.efi`), and `os/tools/make-stick DISK.raw stick.efi` puts it on a disk's ESP. The disk it installs gets the image's ordinary boot image. No released image or downloadable stick is made this way yet.

**One stick for both systems** (T1759). A computer with an Nvidia card gets a system of its own ([spec 28](../../specs/28-hardware-profiles.md)), and one stick holds both:

- `make-stick DISK.raw stick.efi IMAGE` adds that second system to the store of the stick's own, which keeps a file that both have once. It has no start entry on the stick. The stick's boot image is copied last, so a run that ends early leaves no stick.
- It is sealed first. `SEAL_STICK_NVIDIA=DIGEST:CONFIG` with `seal-image` then puts two digests of it on the stick's signed command line: its composefs digest, and the sha256 of its config, which names every layer by its own.
- The installer takes the second system by these two alone. The stick's own is taken in the same way: its composefs digest is on that command line too, and bootc names its manifest. Before anything is written, each is compared with its signed digest, worked out from the store. While it is copied, its config is compared again and each layer; at the end, the installed disk.
- The service picks, and the person is not asked: a graphics card of Nvidia numbered from `1E00` up means the second system, anything else the standard one. The build of the driver's files looks at the list in Nvidia's package: the last card of the older drivers and the first of this one must be the two that `os/elements/nvidia/userspace.bst` names, and the rule lies between them. The journal says which card was seen and which system was taken.
- `/usr/lib/rouge/installer/follow` has a line for each system, `standard NAME` and `nvidia NAME`: the name it takes its updates from. The TEST image's has the first alone, because that image holds both drivers.
- A stick that should hold the second system (by `follow` or by its signed command line) and does not, or not whole, says that it must be made again. It never installs the standard one in its place. A new disk that is full or fails is told as that, not as a damaged stick.

**The stick is read whole before a disk is erased** (T2016). A stick can be damaged and still start. A digest that the kernel is asked for does not show it: the kernel answers from what it noted when the file was written. So everything the installation takes is read once:

- From the screens' first `Probe` on, a child of the service (`rouge-installer --check`) reads each layer from the store, as the copy will, and compares it. It reads one thing at a time, with the lowest priority, so that the screens go first.
- It reads the stick's own system always, since the installer runs from it, and the second one where this computer gets that. A layer that both have is read once. The journal says which systems were read, how many bytes, and how long it took.
- `Start` erases nothing before this has ended well. If it goes on, `Watch` says `checking` with a percentage. The disk is untouched in this step, but there is no way back from it: no call ends a run, and `Restart` is `Busy`.
- One damaged place is enough, and so are five minutes without a byte. Then nothing can be installed from this stick: `Probe` and `Plan` refuse the computer with the code `source`, and a `Start` that waited fails with it and `disk_untouched: true`.
- A stick that fails later, once the disk was erased, is told with the same code and `disk_untouched: false`. After that too, nothing more is offered.
- A reading that was ended from outside (short of memory, say) says nothing of the stick: a `Start` that waited fails with `not_started`, and the next call reads again.

`rouge-install` typed by hand does not read the stick first.

**Windows on another disk** (T2185, section 6). What the screens get:

- `Plan` names in `windows` each disk that stays and holds a drive with its protection on, with one of the codes `windows_active`, `windows_no_key` and `windows_unknown`. The screens stop there and say what to do in Windows first.
- Each of these notes carries `disk`, the `Disk.id` of its disk as a string. The screens find the row by it alone: two disks can have the same model and size, or neither a model nor a serial. A disk that was taken out and put back since the list was made has a new number. The screens then ask `Probe` for a new list, and the plan stays good.
- `Start` of such a plan is `WindowsNotConfirmed` and touches nothing, unless it carries `windows_confirmed: true`: the person's word, given once, on a screen that names the disk. The plan stays good.
- `Start` looks at every disk again, and so does the run, right before its first write. When there would be more to ask by then, `Start` is `DiskChanged`, and the run fails with the same code, `disk_changed`, and `disk_untouched: true`. The person chooses again.
- `start_windows` stands in the answers of `Probe`, `Plan` and `Watch`. When it is true, the last words of the ending are "start Windows once, and look that the protection is on for every drive", whether the system was installed, the installation failed, the computer was refused or the person turned back. It is false once the only paused drive was erased.
- A chip that does not work is `chip_of_windows` instead of `chip_unusable` when a drive that Windows encrypted is in the computer. The screens never say then that the chip can be cleared.

The words we propose for the confirmation: "I have the recovery key for the Windows drive on *disk*, or I no longer need what is on it." Without a recovery key: "I no longer need what is on *disk*."

**The smallest disk** the screens ask for is in `/usr/lib/rouge/installer/smallest-disk`, in bytes, as such a disk is sold. One up to 5 % smaller is taken, since built-in flash is often a little smaller than its name. The engine's own 24 GiB hold whatever the file says, and without the file no disk is offered. The TEST image's file says 24 GiB; the product's will say 64 GB.

**Little room** ([D463](../../decisions/D463-installing-beside-windows.md)): on a disk of less than 100 GB, `Plan` says in `warnings` how much is left for the person's own files (`little_room`): the size less the plan's swap, and less 21 GB for the system, its next version and the core apps of both. The screens show it before the last question, and it stops nothing. The command prints the same as a `NOTE`.

**The screens without a stick.** `python3 os/tests/installer-standin.py /tmp/installer.sock` answers the same interface on that socket, on Linux or macOS, without root, with made-up disks and touching none. A second word says how the run ends (`installed`, `failed_early`, `failed_late`, `room_short`, `discard_stuck`, `disk_changed`, `disk_came`, `stopped`), or that the stick is damaged: found early (`stick_early`), while a `Start` waits (`stick_waiting`), or only after the erase (`stick_late`). With `--slow-stick` every run waits for the stick. With `--windows STATE` one of the disks holds a drive that Windows encrypted (`active`, `no_key`, `unknown` or `paused`). With `--unnamed both` there are two more disks of one size, without a model or a serial, and of both it cannot be read whether Windows encrypted a drive there; with `--unnamed second`, of the second alone. `--help` says more. A run takes 20 s (`--seconds`).

Updates test I9 (`os/tests/updates.py --stick`, workflow `updates`, part IS) starts such a stick under Secure Boot with no network. The stick has no shell: on a TEST image only, `rouge-installer-test.service` runs the script given as the system credential `rouge.test` (`os/tests/stick-guest.py`). It checks that only what may run is active and listening; that an md set stays unassembled and the stick is not offered; that callers other than the screens' user are refused; that a disk changed after it was chosen is not installed; that a made-up Windows drive with its protection on, on another disk, stops the service and the command with the target unchanged, the service too when that disk came after the plan, and that a paused one is told to the end; that a watcher joins again and a second start is Busy; that a killed service leaves an unfinished disk which a new plan installs; that the installed disk starts with Secure Boot on as an ordinary system; and that the stick says it cannot start and switches off when a mount fails, or when the list of what may run is empty.

## The computer's start-up keys (task T2361, TEST only so far)

`rouge-enroll` (`look`, `check`, `write`; its head says each) puts our certificates into a firmware in setup mode: db, then KEK, then the withdrawal notices into dbx, and the platform key last, made for this computer in locked memory and never written. It writes nothing unless every program that a start goes through is one of the running system's own files, its signature holds in full, and it would start under what is about to be written; drivers, add-ons and extra files are refused. A list already as wanted is not written again, and a run after a finished one writes nothing. Without `--keep-held` it keeps nothing of db and KEK but what `--keep-db` and `--keep-kek` name. Checked by `os/tests/test_enroll.py` and, on virtual firmware, I10, I20 and I21.

**The installer keeps what the firmware holds** (`--keep-held`, task T2625), also on a computer with no other system: ours are appended to db and KEK, no list is written anew, and everything held before is read back before the platform key goes in. So Windows and option ROMs go on starting where the person deleted the platform key alone. Only the platform key is replaced.

The installer's service asks for this by itself where it can (`Computer.protection`; `InstallPlan.protection` and `protect` once a disk is chosen; `Watch.protection` at the end). Where it failed, `Watch.protection_note` says why in a code the screens can word: `windows_would_not_start` (`other_would_not_start` below), `windows_keys_missing` (`kek_gone`), or `not_written` for every other reason. These are said at the end of an installation and give no advice: nothing in the installed system writes our keys later, and with the factory keys restored and Secure Boot on our system would not start. The screens do not yet have words for all of it.

| What stays on the computer | Keys |
| --- | --- |
| nothing, or files | written |
| Windows, on another disk that stays | written beside its own |
| Windows, by `rouge-install --into-boot --protect` with Windows' boot manager on the start-up partition | written beside its own |
| Windows' files (another disk), and nothing there that could start them | written, as for a computer with no other system |
| Windows, with db emptied of all but ours | nothing written (`keys_gone`). The plan says so before the installation: a person who then restores the factory keys and deletes the platform key alone gets ours written by it |
| Windows whose boot manager db and dbx would not let start, or that cannot be read | nothing written (below) |
| Windows, with KEK emptied of all but ours | nothing written (`kek_gone`, below) |
| a disk that stays with an MBR table that has a partition marked active, or cannot be listed | nothing written (`other_not_read`) |
| Linux, LVM, encrypted or unreadable disks; other given partitions | not offered |

"Nothing there that could start them" means: every start-up partition of every disk that stays was found, mounted and read, and none holds Windows' boot manager or any other program (`*.efi`) that our loader's signer did not sign. With such a program and no Windows boot manager it stays `other_not_read`. An MBR disk with an active partition stops the keys even without Windows' files: an older Windows may start from it without UEFI, and Secure Boot would lock it out.

**Windows must start under what is about to be enforced.** A db that is not empty may still hold only the maker's certificate, or the other of Microsoft's two. So before the first write `rouge-enroll` reads each Windows boot manager that stays: on the start-up partition shared with it, and on every start-up partition of the other disks (`EFI/Microsoft/Boot/bootmgfw.efi`). Its signature has to hold and lead, through the certificates it carries, to one that db holds (or db names the program's digest); nothing of that chain, nor the program, may be in dbx.

| `why` of `Watch.protection` | What was found |
| --- | --- |
| `other_would_not_start` | db holds nothing it is signed under, or dbx withdraws it |
| `other_unreadable` | a boot manager, or another disk's start-up partition, cannot be read or checked |
| `other_not_read` | another system may stay and no Windows boot manager was found, or an MBR disk that stays has an active partition or cannot be listed |
| `kek_gone` | another system stays and KEK holds no certificate but ours: that system's later updates of db and dbx are signed under a key in KEK and could not be applied |
| `not_saved` | the lists as they are could not be saved on the new system first (below) |
| `no_start_entry` | beside a shared start-up partition, our entry could not be put in the start list, so nothing would lead to our system |

In each, nothing is written and the installation is good. After `kek_gone` the installed system has no way to write our keys later. Before an installation, a person who restores the factory keys and deletes the platform key alone gets ours written beside them; after it, restoring the factory keys with Secure Boot on would keep our system from starting. A dbx entry of a kind that is not read (other than SHA-256 digests and certificates), or a certificate in it that cannot be read, is `other_unreadable`. A platform key that is already there while the firmware says setup mode stops everything (`not_setup`), and a refusal that shows up in dbx after the programs were judged keeps the platform key out (`read_back`). No SBAT or version rule that Windows or its maker may add is: that a boot manager starts is judged by its signature alone.

`rouge-install --protect` runs it once an installation is done and our start entry is written, in a virtual machine of the TEST image only, for the image's own system, and compares with that image's files; nothing it meets fails the installation. The command on a whole disk does not look for Windows on another disk, so there an emptied db is not told as `keys_gone` (the screens do); its boot manager is judged all the same, and nothing is written.

**The lists as they were.** Before the first write, PK, KEK, db and dbx are saved on the new installation in `/var/lib/rouge/machine/firmware-keys-before/`, one file each, named as in efivarfs: four bytes of attributes, then the value (an empty file: there was none). Root alone can read them. They are written through to the disk and read back before anything is written to the firmware. The folder is on `@machine`, so updates keep it and a factory reset removes it. They say what the computer held, so that someone can see what changed, or put a list back with a firmware's own tools or `efitools` if an append ever replaced one. Nothing restores them by itself. `rouge-enroll write` run by hand saves them only with `--save DIR`.

- **A cut among the writes** leaves setup mode, in which nothing is enforced: both systems start, and a new run of `rouge-enroll write` adds what is missing. After the platform key both are under Secure Boot.
- **Undoing it:** restore the factory keys in the firmware's settings. Our certificates and platform key go, and our system then needs Secure Boot off.
- A firmware whose append replaced a list would be seen at the read back, and no platform key written, but that list would be short until the factory keys are restored. Not seen; no real computer's firmware was tried.

## 7. Update

Updates are not automatic yet. As root:

- `rouge-update`, then `systemctl reboot`: fetches the image the machine follows and runs it after the restart; the previous one is kept. When the machine already runs that version, or has it staged, or the name gives a version older than the one that runs, it says so and does nothing else (below, "Versions in order").
- `rouge-update --to NAME`, then a restart: follow another name (a branch's or a commit's tag) and run its image. A name whose image the machine already runs or holds stages nothing; give the name at install instead. Another name is a deliberate choice, so its image is taken even when its version is older than the one that runs; `rouge-update` then says so in one sentence (below, "Versions in order").
- `rouge-update status`: what runs, what is staged, what is kept to go back to, what the next restart starts and what is kept after it, the name followed, and what is set aside (below). `rouge-update status --json` gives the same for programs.
- `rouge-update back`, then a restart: back to the previous version. The version you leave is set aside (below). If an update was staged, it is dropped. When the previous version is the one this computer went back from, `back` refuses, says when, and that `rouge-update --again` installs it.
- `rouge-update --again`: install the version set aside anyway. When it is still on the disk this is instant (nothing is downloaded); then restart.

Some versions may not be skipped (D417). A computer older than one installs it first and says that the update takes two restarts (or more); after the restart `rouge-update-then.service` installs the rest by itself and restarts nothing: on a counted start once that start is marked good, on another once the same things are in place (a person signed in, or the system started with its storage, account service and display drivers); until then nothing is installed over the version in between, and it is looked at again at the next start. The newest is still to come until it is staged or runs, or the version in between is left (`back`, which also ends a download that is under way; a going back; a start that failed). This holds for every way of installing: `--to` installs the version in between first too, and so does `--again` when it has to fetch the version set aside, which then stays set aside until `rouge-update --again` is run once more after the restart. If the version in between cannot be had, nothing is changed: "This update needs version V first, and V cannot be found." If this computer went back from it, the newest is not taken over it: `rouge-update --again` installs the one in between.

The automatic form, `rouge-update --auto`, is what `rouge-update.timer` runs (stages, never restarts); the timer is off until the update policy is decided. When another run of `rouge-update` holds its lock, `--auto` writes one line and exits 0 (a person running it by hand is told, exit 1).

`rouge-update` first finds how much free space the update will be refused without: the updater asks for the whole compressed image free (2.1 GB today), however little it fetches (on 2026-12-21 an update that fetched 214 MB and wrote 485 MB on the disk asked for 2.1 GB). It first checks that there is something new: the version the name gives for this machine (its manifest's digest, and the files' digest its labels carry) against the one the machine runs and the one it has staged. Only then does it add 256 MiB and ask the account service for the room: that much at least, and, if it can be had, about 8/3 of the compressed image (the image unpacked, about what an update that changes most of it writes; to be checked on real updates). If someone is signed in, the service takes that space back from their folder once, never leaving the folder less than 5 % of the disk free (2 GiB at most), and keeps folders from growing into it until the update ends; it does not take more back as the update writes. While the update runs, a signed-in person sees their free space drop by up to that amount, and come back a few seconds after. A sign-in during an update still gets the space it needs. If their files leave too little, `rouge-update` stops before fetching anything and says how much is needed and what can be made free; delete files and try again. Nothing is staged then. If the account service is busy (rearranging space, or a folder is being opened or closed), `rouge-update` asks again for 30 s from its first busy answer; if it does not answer at all, the update is not started. The updater is given 3 h 30 min to fetch and stage; past that, or if `rouge-update` is stopped, the updater is ended first and `rouge-update` stops with an error.

### When a new version does not start (D416)

A version on its first starts is on trial. The boot loader tries it at most three times. It is good once a person signs in, or once the system has finished starting with its storage, its account service and its display drivers in place; the trial then ends. A start on trial that is not good 5 minutes after the kernel started is restarted, unless someone is signed in.

After three starts that were not good, the computer starts the version before, by itself. Once that one has been good too (or has run for 10 minutes), `rouge-update status` shows the new version as set aside, with "did not start", and everything under "After going back" holds: it is not installed again by itself, a later version is, and `rouge-update --again` installs it anyway (on trial again). Until then nothing is installed, so that where the fault is the computer's and both versions fail, neither is set aside.

A version that was good and then stops in emergency or rescue mode is counted the same way, by itself: there is no shell to sign in to, so the computer says "This computer could not finish starting. Trying again." and restarts, and after three such starts it starts the other version (T1540).

While the version that runs is on trial, nothing is installed: `rouge-update` typed by hand (and `--again`) says it is waiting until the start has been checked, which takes seconds, and goes on; after 60 s it gives up and says so. `--again` that only cancels a queued going back installs nothing: it neither waits nor is refused. `rouge-update --auto` leaves it for the next time. `rouge-update back` works at once. A version installed with the updater's own command (`bootc`) is not on trial. Nor is any version on a computer whose firmware does not let the system read the boot loader's counting: `rouge-update` says so in one line when it installs.

`rouge-update` removes a default boot entry when it installs a version: one chosen by name would override the trial. That is `LoaderEntryDefault`, and `LoaderEntryPreferred`, which the key `d` of the boot loader's list writes.

**Where Windows starts by itself** (task T2351) a person has chosen it: `LoaderEntryDefault` is `auto-windows`. That choice stays. Chosen with the key `d`, it is moved there. The same key on a version of ours takes the choice back: that version starts by itself then, until the next update. A version that waits for a restart still gets its tries:

| What happens | What starts |
| --- | --- |
| A restart for an update | the new version, up to three times: `LoaderEntryPreferred` names it, and the loader passes over a version without tries |
| That version is good | Windows from then on: the name goes first, then the counter. Where the name cannot be removed the version is not marked good: it uses up its tries, and then Windows starts |
| It fails three times | Windows. The version before sets it aside once somebody chooses it in the list |
| A restart after `rouge-update back` | the version gone back to, once (`LoaderEntryOneShot`) |
| The computer is switched off instead | Windows. The update gets its tries when somebody chooses our system |
| A restart from a version whose start the loader could not count | Windows: it could not count the next one either |
| Any other restart | Windows |

`rouge-boot-restart.service` writes this at the end of a system that restarts, after `bootc` has put the new entry in its place. `rouge-boot-start.service` (early in a start) and the program that counts a failed start write it again for the next try, where this one is written down on the partition and one is left. The two units run where the loader has either variable, and write nothing where Windows is not chosen. Where the partition cannot be read, an early start changes nothing.

Both look for the choice when the system starts. Made in a running system (`bootctl set-default auto-windows`, as root), it holds at the end of that run only after `systemctl start rouge-boot-restart.service`. Without that, an update that waits gets its tries once somebody chooses our system in the list.

### After going back (task T265, D185)

After `rouge-update back` and a restart, the version you left is set aside:

- It is never installed again by itself. The automatic updates skip it, with one line in the journal.
- `rouge-update` by hand does not install it either: it says that this computer went back from it, and when, and how to install it anyway (`rouge-update --again`). It asks nothing.
- When the name the machine follows gives a later version, the update takes it as usual, by hand or automatically. Until the restart, the version set aside is still the one kept to go back to, so it stays set aside and `back` is refused. Once a version later than the one set aside runs, the version set aside is no longer set aside (it stays in the record's history), the version kept to go back to is the one you went back to, the one that worked, and the version you left is gone from the disk.
- Another build of the version set aside (the same number under another digest: the same commit, built again) is treated as the version set aside, by hand and automatically.
- If the publisher moves the name back to a version between the one you went back to and the one set aside, the update takes it (it is later than what runs), and the version set aside stays set aside although the disk no longer holds it: it was left, and nothing later than it has run. Going back from that version too sets it aside and keeps the earlier one set aside as well (`also_set_aside` below); neither is installed by itself, and both are closed once a version later than them runs. Only the newest is installed by `--again`.
- If the name gives the version kept to go back to (and it is not set aside), nothing is staged: `rouge-update back` starts it.
- While a change of version waits for the restart (after `back` or `--again`), no update is staged: staging then would drop the version to go back to.
- After going back, the machine follows the name the version gone back to followed. When every version came from the same name (the usual case), nothing changes; after a `rouge-update --to`, going back also goes back to the name followed before.

A going back made another way (by a developer with the updater's own command) is noticed by the next run of `rouge-update` that changes something (an update, by hand or automatic, `back` or `--again`), and the version left is set aside the same way; `status` shows it at once, and says how it went back is not known. For a going back that was noticed, the date is when it was noticed. A staging that failed does not hide the change made before it: a going back from that earlier version is still noticed.

Each version is shown by its number, `1.<date>.<N>` (D194: the date and the number of commits of the commit it was built from), and the start of its digest, for example `1.20261222.2787 (sha256:1e6751c3…)`; an image published before versions (its label "0.1") is shown as "unversioned". `bootc status` shows the same number for the image that runs and the one staged, and so do the boot menu's entries. The image's files name no version: `/etc/os-release`, the console's banner and `hostnamectl` say "Rouge" and the variant. A later version with exactly the files of one on the disk (published from commits that changed nothing in the image) is taken as that one: `rouge-update` says there is nothing to update, with both numbers, and asks no room; the updater would refuse to stage it anyway.

#### Versions in order (task T265, stage B)

Versions are told apart by their digest for this machine's architecture, and put in order by their number where a rule needs an order: by the date, then N, within the name the machine follows. An unversioned image is older than every version, so a machine on an image from before versions takes a version as a later one; two unversioned images are not ordered, and "later" then means "not one of these" (as before versions).

- What the name gives is compared with the version that runs. Older (a name moved back by its publisher, or by anyone who can write it): the automatic form says so in one journal line and stays (exit 0); by hand, `rouge-update` says that what the name gives is older than the version this computer runs, with both numbers, and installs nothing (exit 0). It asks no room and stages nothing. `--to` the name already followed is answered the same way.
- The same number under another digest (another build of the version that runs): not taken, by either form, unless both images' files digests are known and differ; it says it is another build of the version that runs.
- When the update's labels cannot be read, its number is not known: while a version runs, nothing is staged and `rouge-update` stops with an error (exit 1); on a machine on an unversioned image the update goes on.
- A version staged is not compared: a name that gives a version later than the one that runs, but older than the one staged, replaces it.
- A version the machine holds is answered as before: the version that runs or is staged, nothing to update; the version kept to go back to, `back` starts it.
- `--to` a name other than the one followed is a deliberate choice of another line of images, whose numbers need not compare with those of the name followed (a branch's count of commits against `main`'s). Its version is not put in order: an older one, another build of the version that runs, or another build of a version set aside is staged; one whose labels cannot be read is not, as what it needs first is not known. When it is older than the version that runs, `rouge-update` says so in one sentence before staging, with both numbers, and that it is taken because it was named; it asks nothing. Everything by digest still applies to it: a version set aside (or set aside before and still in force) is refused with what happened, and the versions the machine holds and the same files are answered as above. The automatic form, a plain `rouge-update` and `--to` the name already followed never take an older version (the coordinator's ruling, T265).

The record is `/var/lib/rouge/machine/update/record.json`, on the machine's own subvolume (`@machine`): the place that persists across restarts and updates and is the same for every version on the disk (`/etc` and `/var` are in memory on our images). A factory reset empties `@machine`, and with it the record: the machine then remembers nothing set aside. The record is written whole (a power cut leaves the old one or the new one), and root's alone. `back` and `--again` write it before they go back, so that a power cut just after still leaves the version set aside. If it cannot be read (damaged, or not written by root alone), `rouge-update`, `rouge-update --auto` and `rouge-update back` say so in one line, keep the file as `record.json.unreadable` and start a new one; `--again` cannot know what to install, and stops; `status` says what is set aside is not known. Automatic updates go on: while a version is set aside it is the one kept to go back to, or it runs with a going back queued, and no update takes the version kept, or stages anything while a change waits, record or not. One exception: after the name was moved back to a version between (above), the version set aside is off the disk and only the record keeps it from being taken. A record written by a later version of `rouge-update` (a later schema) is read: an older version, gone back to, still knows what was set aside.

### What `status --json` says

An interface: Settings reads it. Every field is always present.

| Field | What it is |
| --- | --- |
| `schema` | 1. A later schema adds fields, never changes one, and readers work when a field they know is missing. |
| `follows` | The name the machine follows, or `null`. |
| `running`, `staged`, `kept` | The version that runs, the one staged for the next restart, and the updater's other version on the disk: each `null` or `{"digest", "image", "version", "timestamp"}` (`digest`: the image's manifest digest for this machine's architecture; `image`: the name it came from; `version` and `timestamp`: the image's labels, or `null`). `kept` is the version kept to go back to, except while `next_start` is `"kept"`: it is then the version the next restart starts, and `after_restart` says what is kept after it. |
| `next_start` | What the next restart starts: `"running"`, `"staged"` or `"kept"` (a going back, or an `--again`, waits for it). |
| `next_change` | What waits for the next restart: `null` (nothing), `"update"` (a version staged), `"back"` (going back: the version that runs is set aside), `"again"` (the version set aside, installed again: by going forward to the version kept, or staged when it was fetched), `"other"` (a change made another way, such as the updater's own rollback). Added by stage B. |
| `after_restart` | `{"running", "kept"}`: the version that runs and the one kept to go back to after the next restart, each in the form of `running`; when nothing waits, the same as now. Added by stage B. |
| `set_aside` | `null`, or the version set aside: `digest`, `image`, `version`, `since` (UTC, `2026-12-21T03:46:00Z`), `went_back_to` (a digest), `how` (`"back"`: with `rouge-update back`; `"noticed"`: found later, how unknown), `reason` (`null` until a reason is known; `"did not start"`: the machine itself left it), `on_disk` (whether it is still one of the versions on the disk, so that installing it again is instant). |
| `can_go_back` | Whether `rouge-update back` would go back now. `false` when there is no previous version, when a change already waits for the restart, when the previous version is the one set aside (`back` refuses to start it), when the record cannot be read, and while `update_running`. |
| `can_install_again` | Whether `rouge-update --again` would install the version set aside now: it is on the disk, or the name followed is in a registry (it is then fetched by its digest). `false` while `update_running`. |
| `record` | `"ok"` when the record was read with no error (or there is none yet), else `"unreadable"`: then `set_aside` is `null` but not known (the text form says "not known"), and `record_error` says why. |
| `record_error` | `null`, or why the record cannot be read. |
| `update_running` | Another run of `rouge-update` holds its lock: bootc's state and the record may not belong together, nothing is offered (`can_go_back` and `can_install_again` are `false`), and what is shown may change when it ends. `status` never waits for it and changes nothing. |
| `also_set_aside` | The versions set aside before the one in `set_aside` and still in force (a name moved back to a version between, above), oldest first, each with the fields of `set_aside`; usually `[]`. `--again` does not install them. Added by stage B. |
| `boot_bundle` | `null` (a machine with no boot bundle: every PC), or `{"problem", "given_up"}` on a machine whose variant declares one ([hardware-variant.md](hardware-variant.md), "Boot pieces"): `problem` is why one was not written, or `null` (a held-back update's stays until a later update's bundle goes through; a start's ends at a later start that is in order); `given_up` lists those that did not start twice. |
| `withdrawal` | `null` (nothing to withdraw), or `{"state", "why", "at"}` of the last try, with the version that runs, to withdraw an older signing key (spec 21 section 5): `state` is `waits`, `refused` (the firmware did not take it) or `given`. |
| `then` | `null`, or `{"version", "digest", "after"}`: the newest version of an update that takes more than one restart, still to come after the one staged or running, whose digest is `after`. One update, to a person. |
| `history` | The versions set aside before, oldest first (20 at most; the oldest are dropped first if the record would grow past 64 KiB): the fields of `set_aside` without `on_disk`, and `closed` (UTC) and `closed_by` (`"later"`: a version later than it runs, by number when either has one; `"again"`: installed again; `"runs"`: it ran again some other way; `"back"`: only in records written before `back` refused to lead onto the version set aside). |

What `status` shows is the record as the next run would bring it up to date (a going back noticed, a later version that runs); it does not write it. Its text says, in each state, what is true then: while a going back or an `--again` waits for the restart, the version the restart starts is named in the line "At the next restart" (going back to it, or installed again), and the line "Kept to go back to" names the version kept after the restart; with an update staged, that line names the version kept until the restart and the one kept after it; a version kept that is set aside is marked so, with `back` not starting it.

Not covered yet:

- RAID, LVM and other device-mapper volumes are refused as targets.
- A copy that fails leaves its temporary subvolume on the target disk until the next run, which formats the disk again.
- A power cut between the end of the install and the writing of the keys leaves a system that starts without them; a new run of `rouge-enroll write`, or a new installation, writes them.
- What a report of a going back sends (D185's third rule) is not built: what is collected and whether it is sent are open (Q129, Q172). The record keeps locally what such a report would need.

### For developers of the OS: the updater underneath

Nobody else types these. On a TEST/dev image the updater's own commands still work, and `rouge-update` copes with what they leave:

- `bootc status`: the updater's own view (`rouge-update status` is the one to read).
- `bootc rollback`, then a restart: goes back; the next `rouge-update` notices it and sets the version left aside (above).
- `bootc upgrade` and `bootc switch` do not ask for room: once someone is signed in they are refused with "Insufficient free space" on any disk whose reserve (min(4 GiB, an eighth of the partition)) is smaller than the compressed image. A version staged with them is not in the record, so a going back from it is not noticed.
- `rouge-update` stages by digest: `bootc switch --target-imgref docker://NAME NAME@DIGEST`, so that what is staged is the version the decisions were made on, and the machine goes on following `NAME`.

#### Power cuts during an update (task T270)

What was wrong. bootc writes its boot entries on the EFI partition, a FAT file system, and returned before they were on the disk. On FAT a renamed file's name reaches the disk only when the file itself is written back, while freed space reaches it at once. So a power cut:

- seconds after `bootc switch` or `bootc upgrade` left an empty staged entry, and every later bootc command failed until a person removed `loader/entries.staged`;
- up to two or three minutes after `bootc rollback`, or in the third of a second after bootc's finalize at the restart that applies an update, left the current entries pointing at freed space: the boot loader found nothing, and the firmware showed its own menu.

That second case was seen in every such cut in VMs (x86_64 and aarch64), and the machine needed a person at its screen.

What changed: our bootc carries a patch (`os/files/bootc/patches/0002-…`).

- It puts the partition on the disk after the staged entries are written, before the exchange of the old and new entries, after it (before the old ones are removed), and after each removal.
- Before it removes a staged folder that an earlier command left, it always puts the partition on the disk first, and after the removal too.
- Where a removal fails part way, it still puts what was removed on the disk, and then returns the error.
- Each time it calls syncfs and then fsync: on vfat syncfs writes everything but sends no cache flush to the drive, and the fsync does. Its cost was a few milliseconds in a VM.

Marking a version good renames its entry too (task T2433). systemd-bless-boot syncs the folder before the partition, so a cut in between left the new version's entry empty; its unit now runs `rouge-update boot good`, which does the same rename and then syncfs and fsync. After such a cut the boot loader passes the empty entry over and starts the version from before the update, with nothing on the screen saying so, and bootc can no longer be asked what is installed, so no update comes; with the repair no cut leaves an empty entry. A rename on FAT is still not one step: a cut in the middle of it can leave neither name (`os/tests/entry-cuts.py`: about a third of the states, far fewer when the drive writes in order). The version from before then starts, bootc answers as usual, and the update is staged again when it is next looked for (tested: G8, which looks by hand; that the timer's run does the same is read in `rouge-update`, not run).

bootc reads every `.conf` file in the loader's entries and answers nothing when it cannot read one (task T2626). Then a run of `rouge-update` that changes versions moves each such file that is not this system's (no `bootc_` name, no mention of composefs) to `loader/entries.aside` and asks again; nothing is deleted. A damaged entry of ours stays where it is, as the computer may need it to start, and the command names it and says how to put it right. `rouge-update status` writes nothing and names the file. An entry of ours with nothing in it is moved the same way once another entry of ours names the version that runs: an empty file starts nothing and says nothing, so nothing is lost with it, and a power cut can leave one. Where it was the kept version's, going back is not possible until the next update has come, and the commands say so.

A working entry of another system is moved too, as no update can come while it is there. `rouge-update status` names what lies in `loader/entries.aside`. To start such a system all the same: as root, `systemctl stop rouge-update.timer`, `mv /boot/loader/entries.aside/NAME /boot/loader/entries/`, restart at once and choose it in the boot loader's list. The next update sets it aside again. An entry that bootc could not read either way may also be one the boot loader cannot start.

After a cut that came just after an update was staged (a start with nothing staged removes a staged entry that cannot be read):

- A cut after `bootc switch` or `bootc upgrade` returned: the machine starts on the image it ran; the update is not applied. Its entry stays in `loader/entries.staged`, whole, with its UKI under `EFI/Linux/bootc`. The next `bootc switch` or `bootc upgrade` removes them and stages the update again (updates test P-a).
- A cut while bootc was still staging, before it returned, may leave an empty staged entry (not measured with the patch; it is what bootc as built left after every such cut). Then every bootc command is refused. `bootc status` says:

      error: Status: Getting composefs deployment status: Getting composefs deployment status: Listing bootloader entries: Getting sorted Type1 boot entries: Parsing bls config: Missing 'version' value

  and `bootc switch`, `bootc upgrade` and `bootc rollback` end their message the same way. The next start clears it; without a restart, as root, this does, and the update can then be run again:

      rm -rf /boot/loader/entries.staged

  It removes only the staged update, never the entries the machine starts from (in trial run 50719866113, after each of 10 cuts, it was run and the next `bootc switch` worked).

What remains:

- What was measured: 60 cuts in VMs (30 on each architecture) with a first form of the patch (syncfs alone), none left anything wrong; the same cuts with bootc as built stranded the machine or broke bootc every time. Not measured: cuts inside the sync calls, and real drives with a volatile write cache. A killed VM keeps what it had written in the host's cache, so these cuts could not show a missing cache flush; the fsync was added on the strength of the kernel's source.
- A sync that returned has put the step before it on the disk, on a drive that honours flushes. A cut in the middle of a sync leaves an unknown part of that step written. A drive that tears a sector or ignores flushes may still leave both sets of entries unreadable.
- A write error on the partition that clears is not covered. If a sync after the exchange fails, the command returns an error with the exchange done only in memory. A second bootc command in the same start then syncs without error, since the failed writes are no longer pending, and removes the staged folder, which frees what the disk still names the current entries; a cut after that strands the machine. Our update command will refuse a second command after a failed one until a restart (task T265).
- How a write error on the partition's directory entries is reported is read in the kernel's source, not measured (see the patch's header): once, to the first sync of the partition after it, which may be another process's.
- A disk already stranded by the earlier bootc is not repaired by anything on it, since nothing of ours runs. It needs a person.
- A check of the partition at start that hangs stops the start: systemd's own `systemd-boot-update` and `systemd-boot-random-seed` read the partition before `sysinit.target` (measured in a VM with the check made to hang; not changed by T270).
- Two bootc commands run at once are not made safe: our update command is the only caller and runs them one at a time.
- The exchange of the two entry folders rewrites one directory entry of each in `loader/`. Where the two lie in different sectors of the folder, a cut between the two writes leaves both names on one folder (measured on our disks: see the patch's header).

How long the partition's last writes take to reach the disk, on a given machine (as root, with an update staged so that the hold on `/boot` is in place):

    bootc switch <image> && time sync -f /boot/loader

The tests are updates part P (`os/tests/updates.py --cuts`, below) and the ordering-cycle check of the integrity suite.

## 8. In a VM

The same stick image as a second disk of a QEMU or UTM VM with UEFI (and a TPM, swtpm for QEMU), with a blank disk of at least 24 GiB to install onto. On an Apple Silicon Mac the VM is aarch64: use `rouge-dev-aarch64.raw.zst`, decompressed, as the installer disk (or, from a CI run's artifacts, [mac-vm.md](mac-vm.md)).

One way that was run as written (2026-12-21: an aarch64 guest on an Apple Silicon Mac, with Homebrew's `qemu`, `swtpm` and `zstd`, QEMU's own edk2 firmware, no Secure Boot), from a folder that holds the download:

```
zstd -d rouge-dev-aarch64.raw.zst -o rouge-dev-aarch64.raw
cp "$(brew --prefix qemu)/share/qemu/edk2-aarch64-code.fd" code.fd && truncate -s 64m code.fd
truncate -s 64m vars.fd
qemu-img create -f qcow2 target.qcow2 32G
mkdir -p tpm
swtpm socket --tpm2 --tpmstate dir=tpm --ctrl type=unixio,path=tpm/sock --terminate --daemon
qemu-system-aarch64 -accel hvf -machine virt -cpu host -smp 4 -m 4096 \
  -drive if=pflash,format=raw,unit=0,readonly=on,file=code.fd \
  -drive if=pflash,format=raw,unit=1,file=vars.fd \
  -device qemu-xhci -device usb-kbd -device usb-tablet \
  -drive if=none,id=stick,format=raw,file=rouge-dev-aarch64.raw -device usb-storage,drive=stick,bootindex=0 \
  -drive if=none,id=target,format=qcow2,file=target.qcow2,discard=unmap -device virtio-blk-pci,drive=target,bootindex=1 \
  -netdev user,id=n0,hostfwd=tcp:127.0.0.1:2293-:22 -device virtio-net-pci,netdev=n0 \
  -chardev socket,id=chrtpm,path=tpm/sock -tpmdev emulator,id=tpm0,chardev=chrtpm \
  -device tpm-tis-device,tpmdev=tpm0,ppi=off \
  -device virtio-gpu-pci,xres=1280,yres=800 \
  -chardev socket,id=ser0,path=serial.sock,server=on,wait=off,logfile=serial.log -serial chardev:ser0 \
  -display none -daemonize -pidfile qemu.pid
```

- The two firmware files must be 64 MiB each, which is why they are padded.
- `ppi=off` is needed: without it QEMU stops under HVF.
- `swtpm` ends when QEMU closes (`--terminate`): start it again before each start of the VM. Keep the `tpm` folder with `vars.fd` and `target.qcow2`: the installed machine's area is sealed to that TPM.
- In this form there is no window: root's console is on `serial.sock`, and SSH is `ssh -p 2293 root@127.0.0.1` once a key is on the stick (section 4, step 5). With a window (`-display cocoa` in place of the last line) the console is in the window; that form has not been run by us.
- The disk to install onto is `/dev/vda` there. The install took 116 s. Afterwards, "remove the stick" is the same two commands without the stick's `-drive` and `-device usb-storage` pair.

## 9. When it goes wrong

- The stick starts again instead of the disk: remove the stick, or pick the disk in the boot menu.
- The firmware does not start the stick or the disk: Secure Boot may be on (section 3); the firmware may also be set to start only from certain devices or in legacy (BIOS) mode, which our image does not support.
- No account `dev`, and the machine area fails: the area was made with the machine's TPM, and the TPM is now off in the firmware or was cleared. Switch it back on. (A machine that never had a TPM does not fail this way: see section 2.)
- `rouge-install` says the image cannot be read: no network, or the name does not exist; nothing was written. `--from-self` needs no network.
- `rouge-install` says there is no security chip: switch the TPM on in the firmware's settings. On a machine that has none, the TEST/dev image takes `--without-chip` (section 2).
- `rouge-install` says the security chip does not work for this system: clear it in the firmware's settings (another system may have set it up; have that system's recovery key first if you keep it), then start again. If it says that Windows may have set it up, a drive that Windows encrypted is in the computer: do not clear the chip while you need that drive.
- `rouge-install` stops for a drive that Windows encrypted: pause its protection in Windows first (section 3), then start from the stick again.
- `rouge-install` says a disk or a partition cannot be read: check its connection, or take another disk.
- `rouge-install` calls a partition a member of a storage set (LVM, RAID, or a LUKS encrypted volume, even a closed one): it does not erase such a disk. If you mean to erase it, check the disk's serial, clear that partition by hand with `wipefs --all` on it, and start again.
- `rouge-update` cannot reach the update: no network, or the name the machine follows was removed; `rouge-update --to` another.
- `rouge-update` says there is not enough free space: the files of the people signed in leave too little; delete some, or sign them out, and try again.
- `rouge-update` says the account service does not answer: it may be restarting; try again in a minute (`systemctl status rouge-accounts`).

## 10. What "every test passed" means

`latest` moves only after a run of `main` in which every job passed: both images built and linted, the integrity, update and account tests, the sealing of the x86_64 image (`dev-seal`), both installer disks made, and the aarch64 disk started (os/tools/dev-tag, profile `dev`). It never moves back to an older commit. The integrity, update and account tests boot x86_64 only. For aarch64 they are the lint and the initramfs checks, and one start of the downloaded installer disk under QEMU (job `dev start (aarch64)`, `os/tests/dev-start.py`): it must reach the automatic root login within 15 minutes (the arm64 runner has no KVM: emulated, it takes about 2.5 minutes), `bootc status` must succeed and show the image of `rouge-dev:latest` with the digest that was pushed, nothing staged and no rollback. The system's state after that start is reported, not judged. The x86_64 images are tested sealed with throwaway keys and published sealed with the lab's key; the aarch64 one tested at its start is the one published.

The aarch64 disk is started under emulation there (the hosted arm64 runners have no KVM), on a fixed processor model, `neoverse-n1`, not on QEMU's `max`. With `max` the kernel uses every extension QEMU offers, and in base run 51241183164 it died twice on one disk in its memory-set instructions as that QEMU emulates them, after starting on the runs before; `latest` did not move for that commit. So this start no longer exercises pointer authentication, BTI or 52-bit addresses; real machines and the Mac's hypervisor exercise what their processors have. When the start fails, its line now names a dead kernel (`os/tests/dev-start.py`).

Keeping the downloads: a Release file must be under 2 GiB, the job that makes the disks fails at 1.9 GiB (2.04 GB), and past that limit the disks move to other hosting (D189, Q177). On 2026-12-21 the aarch64 disk was 1.87 GB (1.745 GiB), about 165 MB under that limit.

## How it is tested

What the tests show, and no more.

The unit tests (`os/tests/rouge-install-unit.py`, in the lint jobs) give the command's decisions facts and check the verdicts: the kind of device, from sysfs trees shaped as the kernel makes them (a SATA disk, NVMe with and without native multipath, virtio, eMMC: erased; device mapper, RAID, loop, zram, nbd, optical, eMMC boot areas, a disk name with no device or made of another disk, a name of no known kind, a partition: refused); sectors of 512 and 4096 bytes; each refusal of the list above, swap and storage-set signatures included; the description taken again, fact by fact; the image's digest from a manifest or an index, and the copied image's digest, architecture and bootc label; the key files' limits and the keys' contents; the new partition table, the root ending at the disk's last whole MiB, with and without swap after it; a cut installation told by the partition's name; the security chip's verdicts, with stand-in programs; the drives that Windows encrypted, made up (`os/tests/windows_drive.py`): on, on without a recovery key, paused, never switched on, opened by a password, each of the header's three copies damaged, and headers that lie about places and lengths. cryptsetup reads the same from the made-up drives, and our reading agrees with it on its 18 test volumes, which Windows made (compared by hand, T2185). None of those hangs on a security chip.

Updates tests I1 to I3 (`os/tests/updates.py --install`, workflow `updates`, x86_64 under KVM, OVMF and swtpm), with images served from a registry on the test machine, not from GHCR. The TEST image is the installer; three blank NVMe disks, filled at both ends with known data.

- I1, the refusals: each case's set-up is checked on its own, and a case passes only when `rouge-install` itself ran and refused with its own reason and status. The disk the system runs from (by name and by a device node made for it), a partition, a disk 1 MiB under 24 GiB, no terminal, an old flag, a local name to follow, an image that does not exist, a private key, a key file that is a pipe, a mounted file system, a btrfs and a vfat each mounted only in another mount namespace (the vfat seen only by the exclusive open), a loop device over a partition and that loop device as the target, device mapper over a partition and that device as the target; then a wrong name typed and end of input at the question. Every target's whole-disk hash is unchanged after them all.
- I1, the installs: one from the registry, which must show the registry's digest and ask the question, and one of the installer's own image with the VM's network card cut, both onto disks of 24 GiB, the smallest the command accepts. The second runs on a terminal that is closed 25 s after the answer, as a dropped SSH connection closes it: it must go on to the end, leave `Installed on` with the installer's composefs digest in the journal, and exit only then (status 129, the hang-up it held). The installer's full mount table and its loop devices are the same before and after (a mount of the installer's own ESP by systemd's automount on `/boot`, which any reader of `/boot` triggers, is listed apart and not counted), and no work folder is left.
- I2, the first disk alone, Secure Boot on: it runs image `ours` with the manifest digest the registry's layout gives for it (read on the test machine, not from the VM), follows its name, its root fills the disk, the machine area opens, its ESP's key file holds exactly the key given, and SSH as root with only that key (no agent) succeeds; `dev` is signed in with its folder open, and the root's free space at that moment is recorded; then `rouge-update` stages the image at its name (the layout's digest for it) and runs it after a restart, and `bootc rollback` brings the first back.
- I3, the second disk alone, Secure Boot off: it runs the installer's own image (its composefs digest, read on the installer before the install; a missing digest fails), follows its name and fills its disk.

Updates tests R1 to R4 (`os/tests/updates.py --room`, workflow `updates`, part MS; task T262) check `rouge-update` on the update test's 16 GiB disk with `dev` signed in, the disk on which the reserve alone is smaller than what bootc asks for, and record the root's free space before each update:

- R1: `bootc switch` alone is refused for space and nothing is staged; `rouge-update --to` then stages the image (the registry layout's digest), which runs after a restart; while the room is held `dev`'s folder is smaller, and 15 s after the command ends nothing is held and the folder has grown again. Then, with nothing new, `rouge-update` says so, exits 0 and asks no room; and while the room was held the folder was not shrunk again as the update wrote (unless the partition fell below its reserve).
- R2: `dev`'s files are made to fill the folder so that it cannot give the room while keeping its headroom; `rouge-update` exits 3 with the plain message, nothing is staged or held, the folder keeps its size, and nothing but the image's description is fetched.
- R3: `dev`'s folder holds 1 GiB at its top, so the take-back moves data; the power is cut while it resizes the folder; after the restart `dev` is signed in, the data reads back identical, scrub and the device's error counters are clean, the folder's size rule holds and nothing is held; `rouge-update` then stages the image.
- R4: a second account whose folder is full and signed out signs in while a room request is held open from the guest for everything the folders can give: it is not refused, has at least 32 MiB free, and can delete a file; then the hold is released.

Updates tests B1 to B7 (`os/tests/updates.py --back ours,two,a --order v20,v10,v30,v15`, workflow `updates`, part B; task T265) take one machine from the installed TEST image A through every path a person can take after going back, with the record read after each restart. The machine follows the registry's tag `follow`, which the test moves as a publisher would: to `ours` (the version that works), to `two` (the one gone back from), then to `a` (a later one: A's image, which the disk no longer holds by then). After a going back, the machine follows what the version gone back to followed, so every version in the test is first taken from that tag.

- B1: `ours`, then `two`, each staged by `rouge-update` and run after a restart; `rouge-update back` says a restart applies it, sets `two` aside and shows nothing of the updater's own; after the restart `ours` runs, and `status --json` says `two` is set aside (by `back`, since the same time as before the restart, gone back to `ours`), on the disk, and can be installed again. The record's folder is on `@machine`, 0700, and the file 0600, root's.
- B2: `rouge-update` by hand, the tag giving `two`: exit 0, nothing staged, no room asked; it says when this computer went back from it and how to install it anyway, asks nothing and names no updater command.
- B3: `rouge-update --auto`: exit 0, one line, nothing staged.
- B4: `rouge-update --again`: under a minute, under 1 MiB received; before the restart `status` names `two` in the line of the next restart (installed again), not as the version kept to go back to, which is `ours`, after the restart (`status --json`: next change `again`); `two` runs after the restart; the record closed, `ours` kept.
- B5: `back` again and a restart; then `a` under the tag, published as an index of two architectures (as the published images are); `rouge-update --auto` stages it (the updater reports the platform's manifest digest), and `two` stays set aside and kept, with `back` not offered, until the restart; after it `a` runs, the record is closed, `ours` (the version that worked) is kept, and `two` is not among the updater's deployments.
- B6: the updater's own rollback and a restart: `ours` runs; the next `rouge-update --auto` sets `a` aside (how: noticed), skips it and stages nothing; the record holds after one more restart.
- B7 (stage B, versions in order), on the same machine: `v20`, `v10` and `v30` are copies of `two`, `a` and `a` with made-up versions `1.20000101.20`, `.10` and `.30` (only a label differs, so their files are those of images the disk no longer holds then). The tag moves to `v20`: `--auto` stages it (`ours`, which runs, is unversioned), it runs after a restart with its number shown, and `a`, set aside and unversioned, is closed. Then to `v10`, older and not on the disk: `--auto` exits 0 with one line saying it is older and stages nothing; by hand, exit 0, it says it is older than the version this computer runs with both numbers, asks nothing, names no updater command, asks no room, stages nothing. Then to `v30`, later: `--auto` stages it, `status --json` says an update waits and that after the restart `v30` runs and `v20` is kept; after the restart `v30` runs, with its number. Then by hand under their own tags (not the name followed): `--to` `v20`, now the version kept, stages nothing and says `back` starts it; `--to` `v15` (a copy of `ours` with `1.20000101.15`: older than `v30`, its files not on the disk) is staged, with one sentence saying it is older, with both numbers, and that it is taken because it was named.

The decisions themselves, state by state and form by form, and the paths against a model of the updater's deployments, are in `os/tests/rouge-update-unit.py` (the lint jobs).

The publishing (workflow `dev`, job `dev tag`, `os/tools/dev-publish`) runs whole on a work branch whose head commit's message holds `[dev]`, against a registry on the runner: the same pushes (the x86_64 one registry to registry, from a stand-in of `dev-seal`'s image), the index read back for each architecture, the tag's decision and its move, the Release's files and the versions to prune printed, not done. Writing to `ghcr.io` or the Release from anywhere but `main` is refused by the tool itself (its self-test, in the lint jobs, with the pruning's and the index's cases).

Updates tests I4 to I8 (`os/tests/updates.py --install-cuts`, workflow `updates`, part IC; task T1559), with the installer's own image and no network for the installs. The power is cut at places in the program, through a wrapper that stops it before the programs it runs; a cut is QEMU killed, so what the guest had sent to the disk stays.

- I4: a cut after the disk's name is typed and before the first write leaves the disk's contents unchanged; a cut after the new table, 8 s into `bootc install`, and before the last write leave the root named `rouge-incomplete`, and the next run says so and installs; a cut right after the last write leaves it named `root`. A copy of the disk of each cut is started: none of the unfinished ones starts our system, the finished one does. And memory-backed file systems, process 1's `/var/tmp` among them, grow by less than 400 MiB while bootc installs.
- I5: 24 GiB less 1 MiB, and 24 GiB with 2 GiB of swap, are refused with nothing changed; with swap on a 26 GiB disk it is the third and last partition, of our own type.
- I6: no TPM, and a TPM whose owner hierarchy was given a password, are refused with nothing changed; `--without-chip` reaches the question where there is no TPM.
- I7: a disk with Windows-like contents (a BitLocker-like volume among them) and one with Linux-like contents (one partition with contradicting signatures) get the new table, and bytes planted in them read as zeros afterwards (the VM's disk honours a discard); a further disk is unchanged at the end. These two runs stop once the table is made.
- I8: the disk I4 installed starts as a new machine with Secure Boot on; `rouge-update` says there is nothing to update, asks the registry for no layer and stages nothing.

Updates test I15 (`os/tests/updates.py --install-beside`, workflow `updates`, part IG; task T1876) installs into given partitions of an NVMe disk with 4096-byte sectors. Another system's partitions stand around them (random bytes, and a file system of the type of `/home`), and the start-up partition holds files.

- The disk's name typed instead of the root partition's changes nothing on the disk.
- The power is cut 8 s into `bootc install`, and then in three runs, one after the other: before the root names its start-up partition (nothing of ours is there then), after it (the screen of a computer that cannot start is there, and nothing that the firmware starts), and right after the root's mark is wiped; the run after that asks about what the root holds, and installs. Then the root is made anew by hand, and the power is cut while the first system's files are cleared from the start-up partition; the run after that installs too. Each time every byte outside the two given partitions is as before, and so are the other files on the start-up partition.
- After each installation the screen's program is there as the image has it, its words for an unfinished installation are not, and the firmware's list has our entry once and first, with the other entries and their order as before.
- The state between the two last writes, made by hand (the old label beside an `@os`), with another subvolume mounted by itself, is refused as an installed system, with nothing written.
- That same disk then starts alone, with Secure Boot on: none of the other partitions is mounted or swapped to. It updates and goes back, and the rest of the disk is still as before.
- A whole blank disk with 4096-byte sectors gets its table and both file systems. It is not started.

Updates test I16 (`os/tests/updates.py --stick-second`, workflow `updates`, part IG; task T1759) starts a stick with a second system in its store, under Secure Boot and with no network. The image `two` plays the system for Nvidia cards. The test's script lays a made-up card, a `follow` with two lines and the size of 64 GB over the real files before the service starts.

- A disk of 62 GB is offered, and one of 60 GB is refused as too small.
- With that system's name in the store hidden, the computer is refused.
- The stick is read whole, and only then the second system is installed. Its disk starts alone with Secure Boot on, has the composefs digest that the stick's command line gives, and follows the second name.

Updates tests I17 and I18 (same part; task T2016) start that stick with one bit flipped on its disk, below the file system. It is a USB stick there that gives 30 MB/s.

- I17, a file of the stick's own system, and a person who is quick: `Start` waits with a percentage, then says that the stick is damaged. The target disk holds, bit for bit, what it held.
- I18, a file that only the second system has, and 1 GiB of memory: refused on a computer that gets this system, offered on another. It also notes how late a timer and small reads from the stick come while it is read.

Updates test I19 (`--install-windows`, part IW; task T1619) installs beside a stand-in for Windows: its partitions as Windows lays them out, a start-up partition of 100 MB with files named as its own, a boot partition and a root. No Windows runs. The stand-in for its start-up program is one that the firmware takes under Secure Boot and that says on the console that it runs.

- The start-up partition has its label as Windows leaves it, in the root folder alone.
- The power is cut once our loader is on the start-up partition and the system has no name yet. Every file there is as before, and the other system starts by its own entry before anything is recovered.
- A file of somebody else's in `loader` then refuses the partition, and nothing changes. Without it the next run installs, here beside a system that has no fallback file by then. There is none afterwards, nor after the first start of ours.
- After the installation the firmware's list has our entry first and the others as they were. The firmware that knows nothing of ours starts the other system by its fallback file. With an entry for our loader, which this test writes for those starts, ours starts with Secure Boot on. Its first setup reads our boot partition, not the loader's.
- From right after the installation on, a start, a power cut in it and a shut-down change no bit of the start-up partition. Nor do a later loader of the same version, an update, a version that fails three times in the initramfs and is left by itself, that version taken again, and going back.
- With the mark of a partition that was not unmounted on both start-up partitions, a start takes it off ours, and changes no bit of the other.
- An older loader of ours there is replaced, and nothing else. So is one whose signing key the update withdraws. The partition is read-only again after each. Nothing outside the three partitions changes at all.

To be seen with a real Windows, since I19 has none:

- After a power cut in the middle of replacing our loader there: whether Windows mends the partition by itself at its next start. If not, whether the three commands above do, and whether the next start of ours then finds no damage and replaces the loader.

Updates test I21 (the same part, `os/tests/both_systems.py`) is about Secure Boot on. The firmware holds another maker's certificate, a throwaway one that stands for Microsoft's, and our throwaway keys. The stand-in is signed with the maker's key and says the registers PCR 4, 7 and 11. The other system is on the same disk on one computer, on a second disk on the other.

- **The installer writes the keys itself** (`--protect`, task T2625), on firmware in setup mode that holds the maker's certificate and a digest in dbx: both are there afterwards, with ours. Our entry in the firmware's list is the installer's own; the other system's is the test's.
- On both computers ours starts, and the stand-in starts from our list and from the firmware's own list with the same three registers, before an update of ours, after it and after going back. Started by our loader itself, as we do not do, PCR 4 and 7 differ.
- **A computer as it is bought, with the maker's keys alone,** starts neither our stick nor the installed system while Secure Boot is on: the firmware says "Access Denied" and goes on to the next entry of its list. Nothing of ours tells the person why. With Secure Boot off, both start.

Not shown: a real Nvidia card, and the product's two images on one stick.

Not shown: a cut on a real disk with a write cache; the discard on real hardware; a real TPM that another system set up; a real disk that had Windows or BitLocker.

The lint job checks that the TEST image carries `rouge-install`; `os/files/product-absent` lists its element, so a product image that would carry it fails before the build.

Updates tests P (`os/tests/updates.py --cuts 2,3,3`, workflow `updates`, x86_64 under KVM, OVMF with Secure Boot and swtpm; task T270), on the installed TEST image and one image to update to. Each criterion was first seen failing with bootc as built, in trial runs 50719866113 and 50730660452:

- P-b: 3 power cuts 2 to 5 s after `bootc rollback`. Each time the machine starts on the image the rollback chose, and `bootc status` works.
- P-c: 3 resets from inside the machine, 0.3 to 1.5 s after bootc's finalize began at an update restart. Each time the machine starts, on the new image when the cut came after the finalize, and `bootc status` works.
- P-a: 2 power cuts 1 to 5 s after `bootc switch`. Each time the machine starts, on the image it ran, and `bootc status` works. The partition's check at start must find no file without its name and no freed cluster, and the staged entries left behind must be whole. After the last cut, the next `bootc switch` must work and stage whole entries in their place.
