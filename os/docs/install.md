# Installing the TEST/dev image on a machine

How to put the TEST/dev image on a disk of your own, from a USB stick, and update it (task T214). Steps marked **not yet available** need an image that we publish, which is not done yet: until then a stick is made from a CI run's artifacts by someone with access to them.

Installing erases a whole disk. Read section 6 before you start, and keep any disk you care about disconnected while you install.

## 1. What you get

The TEST/dev image ([dev-image.md](dev-image.md)): root logged in on every console, an SSH server that takes keys only, and an account `dev` whose password is published (`rouge-dev`) and whose folder opens at every start. It is sealed with TEST keys, never the product's. Do not put anything personal on it.

## 2. What you need

- An x86_64 PC with UEFI. A TPM 2.0 is used when the machine has one. Without one the TEST/dev image still works, its account included, but the machine's own area is then opened with a key kept on the disk: whoever has the disk has it, and the system says so at every start ([dev-image.md](dev-image.md), "With no TPM at all"). The product image has no such mode.
- A USB stick to hold the installer: at least the size of the installer disk image (published beside it), all of it erased.
- Wired network, unless you install the stick's own image (section 6).
- A whole disk to install onto, of at least 24 GiB (25,769,803,776 bytes; a disk sold as "24 GB" is smaller and is refused; take 32 GB or more). Below that, once someone has signed in, an update is refused for want of space (section 7). Installing beside another system is not supported: the disk is erased whole.

A disk image written straight onto a disk (`dd`) is not a supported install: its root stays the size of the image, and a root that small has no room for an update. Install with `rouge-install`, which makes the root the size of the disk.

## 3. Secure Boot

A PC's firmware trusts its maker's and Microsoft's keys; our TEST image is signed by neither, so with Secure Boot on the firmware refuses the stick, usually without a message. To start it, Secure Boot must be off.

Before you change a firmware setting, know how to get your current systems back: a system that uses BitLocker or another disk encryption tied to Secure Boot may ask for its recovery key afterwards; have it. Note the settings you change, so that you can set them back.

You could instead add our TEST certificate to the firmware's list, but then the machine trusts anything that key signs, and that key is a CI secret, not a release key. Do not.

## 4. Make the stick

**Not yet available:** the installer disk image is not published. When it is:

1. Download the image and its `.sha256` file, and check it: `sha256sum -c rouge-dev-x86_64.raw.zst.sha256` (macOS: `shasum -a 256 -c`). Stop if it does not say OK.
2. Find the stick. Plug it in, then list the disks: Linux `lsblk -o NAME,SIZE,MODEL,SERIAL,TRAN,RM,MOUNTPOINTS`, macOS `diskutil list external`. The stick is the one of its size and model that appeared when you plugged it in (`TRAN` usb, `RM` 1); if in doubt, unplug it, list again, and see which one went away. Set a variable to its name, by its persistent name where there is one, and nothing else on the line:
   - Linux: `STICK=/dev/disk/by-id/usb-...` (the full name, from `ls -l /dev/disk/by-id/`), or `STICK=/dev/sdX` with the letter you found.
   - macOS: `STICK=diskN` with the number you found.
3. Check that the name is a removable disk, and unmount what is mounted from it:
   - Linux: `[ -b "$STICK" ] && [ "$(lsblk -dno RM "$STICK")" = 1 ] && echo "removable disk: go on" || echo "STOP"`. Then `lsblk -no MOUNTPOINTS "$STICK"` lists what is mounted; `sudo umount` each path it shows.
   - macOS: `diskutil info "$STICK" | grep -E 'Device Location|Removable Media'` must say External and Removable; then `diskutil unmountDisk "$STICK"`.
4. Write the image, checking that both steps succeed:
   - Linux (bash): `set -o pipefail; zstd -d -c rouge-dev-x86_64.raw.zst | sudo dd of="$STICK" bs=4M conv=fsync,nocreat status=progress`. `conv=nocreat` makes `dd` fail instead of creating a file when the name is not there; with `pipefail` the pipeline's status is that of both commands.
   - macOS: `zstd -d rouge-dev-x86_64.raw.zst -o rouge-dev.raw`, then `[ -c "/dev/r$STICK" ] && sudo dd if=rouge-dev.raw of="/dev/r$STICK" bs=4m`, then `sync` and `diskutil eject "$STICK"`.
   - Windows: decompress it, then use a disk writer that writes a raw image to a whole disk.
5. Optional: to reach the stick's system over SSH, put your SSH public key on its ESP (its first partition, label `EFI-SYSTEM`) at `loader/credentials/rouge.dev.authorized_keys.cred`, one key a line. Without it, use the console, where root is logged in.

## 5. Start from the stick

Plug in the stick and the network cable, and choose the stick in the firmware's boot menu (a key at power-on: F12, F11, F8 or Esc on most PCs). The console logs in as root and shows the SSH host key. From another machine: `ssh root@ADDRESS`; the address is printed by `ip -4 -br addr` on the console.

## 6. Install

Find the disk to erase, with its serial number:

```
lsblk -o NAME,SIZE,MODEL,SERIAL,TRAN,FSTYPE,LABEL,MOUNTPOINTS
```

Check the serial against the disk's label or the firmware's list if two disks look alike, or disconnect the ones you keep. Then, with `DISK` replaced by that disk's name:

```
rouge-install --follow ghcr.io/rougeos/rouge-lab:lab --ssh-key /root/my-key.pub /dev/DISK
```

- `--follow NAME`: the image the installed machine updates from. Today the only published one is `ghcr.io/rougeos/rouge-lab:lab`, the lab's image (x86_64, moved only by a run of `main` that passed every test). **Not yet available:** a published name for the TEST/dev image of each architecture.
- Without `--from-self`, the image is pulled from `--follow` (or from `--from NAME`). Before anything is written, the name is resolved once to one digest (the image for this machine's architecture), and that image is checked to be a bootc image for this architecture; the digest is shown at the question, and the image is then copied by that digest, not by its name. `--from-self` installs the stick's own image without the network; the machine still follows `--follow` for its updates.
- `--ssh-key FILE`: a file of public keys, one a line (`type key [comment]`); give `--ssh-key` again for each further file. Each file must be a regular file of at most 64 KiB (a larger one is refused, never cut) and UTF-8 text, and each line a whole key whose type is the word before it; a line with options, a private key, or a key cut short is refused. They are read once, before the question, and written to the new disk's ESP: the installed machine's root accepts them over SSH, and the account `dev` is made and signed in at its first start ([dev-image.md](dev-image.md)). Copy your public key to the stick first (for example with `scp`).
- `--proxy URL`: an HTTP proxy for the registry (`http://host:port`). Nothing is taken from the environment: the programs it runs get a fixed `PATH` and nothing else of yours.

What `rouge-install` checks, before anything is written:

- The disk is a plain physical disk: a whole disk, attached to a device (not built by the kernel from other devices), of a known kind (`sd`, `vd`, `nvme`, `mmcblk`). Device mapper, software RAID and LVM volumes, loop, zram and network block devices, optical drives and an eMMC's boot areas are refused, by name and by kind, with the reason.
- Its logical sectors are 512 bytes.
- It is not the disk the system runs from (if that cannot be told, it refuses).
- Nothing holds the disk or its partitions: it asks the kernel by opening each exclusively, and also refuses a mounted file system (in any mount namespace it can see), swap, device mapper, a loop device, a device of a mounted btrfs.
- No partition is a member of a storage set (LVM, RAID, LUKS, any `*_member` type, a btrfs of several devices), and every signature on it can be read. If udev or the partition listing cannot describe the disk, it is refused: nobody is asked to confirm a disk that could not be described.
- The disk is at least 24 GiB.
- Every program the run needs is there (each is then called by its absolute path).
- The image: as above.

It then shows the disk's model, size, serial, WWN, persistent names and partitions, the image and its digest, and asks you to type the disk's name. Anything else stops it with nothing written. It runs only at a terminal.

After the answer it describes the disk again, whole, and stops if anything differs from what it showed. From then on the disk is followed by its kernel sequence number, a number the kernel never gives another disk while the system runs: every write goes through that number, and if the disk is unplugged or replaced, it stops. It lays the disk out as ours (a 1 GiB ESP and one btrfs partition that fills the disk), copies the image onto it, checks that the copy has the digest shown (for `--from-self`, the composefs digest of the stick's own system, checked after the install) and installs it with the stick's own bootc, which reads the image as data. It checks the new partition table again at the end. Ctrl-C, and the other signals that stop a program, are held from the first write until the keys are written and every mount is gone, then acted on. So if your SSH connection drops during the install, it goes on to the end: each step and the last line (`Installed on ...`, or `FAILED` with what the disk holds) are also written to the stick's journal, where you read them after connecting again with `journalctl -t rouge-install` (the journal of the stick lasts until it is restarted). In an aarch64 VM on a Mac this took 148 s from the stick's own image onto a 24 GiB USB disk.

If it stops before the end, it says what the disk holds at that point. Once the erasing has begun, the disk's earlier contents are gone; the disk will not start, or not as installed. Check that you are naming the same disk (its serial) before running it again. A new run installs again; if the interrupted run left signatures that cannot be read (ambiguous or half written), the new run refuses the disk and names the exact command that clears them (`wipefs --all /dev/disk/by-diskseq/N-partK`): run it only after checking that this is the disk you mean to erase. If the run was stopped after the system was installed but before the keys were written, the machine may start without your keys (no SSH); a new run installs again.

What it does not check:

- No signature of the image is checked. What protects you is the registry's TLS (the name's host), the digest you were shown, and, with Secure Boot on, the firmware's check of the signed kernel image when it starts; on the TEST/dev image that signature is by TEST keys.
- Between the second description and the end of the erasing (a few seconds), another program running as root on the stick could act on the same disk. That is outside what this command defends against: nothing else should be using the disk, and on the stick nothing else is.

Then `poweroff`, remove the stick, and start the machine.

## 7. Update

Updates are not automatic. As root:

- `bootc upgrade`, then `systemctl reboot`: fetches the image the machine follows and runs it after the restart; the previous one is kept.
- `bootc status`: what runs, what is staged, and the name followed.
- `bootc rollback`, then a restart: back to the previous image.
- `bootc switch NAME`: follow another name (a branch's or a commit's tag). bootc refuses a name whose image the machine already runs; give the name at install instead.

Not covered yet:

- On any disk: bootc asks for the whole compressed image free before it stages an update (2.0 GB today), however little it fetches, and a signed-in account's folder is given all the free space above a reserve of min(4 GiB, an eighth of the partition). When the compressed image grows past that reserve, the update is refused with "Insufficient free space" until task T262 lets the update ask the account service for room. On a 24 GiB disk the root partition is 23 GiB and the reserve an eighth of it, about 2.87 GiB.
- Going back to the previous image and forward again by hand is being redone (task T265).
- Disks with 4096-byte logical sectors are refused (a later task); so are RAID, LVM and other device-mapper volumes as targets.
- A copy that fails leaves its temporary subvolume on the target disk until the next run, which formats the disk again.
- A power cut between the end of the install and the writing of the keys leaves a system that may start without them; a new run installs again.

### Power cuts during an update (task T270)

What was wrong. bootc writes its boot entries on the EFI partition, a FAT file system, and returned before they were on the disk. On FAT a renamed file's name reaches the disk only when the file itself is written back, while freed space reaches it at once. So a power cut:

- seconds after `bootc switch` or `bootc upgrade` left an empty staged entry, and every later bootc command failed until a person removed `loader/entries.staged`;
- up to two or three minutes after `bootc rollback`, or in the third of a second after bootc's finalize at the restart that applies an update, left the current entries pointing at freed space: the boot loader found nothing, and the firmware showed its own menu.

That second case was seen in every such cut in VMs (x86_64 and aarch64), and the machine needed a person at its screen.

What changed: our bootc carries a patch (`os/files/bootc/patches/0002-…`).

- It puts the partition on the disk after the staged entries are written, before the exchange of the old and new entries, after it (before the old ones are removed), and after each removal.
- Before it removes a staged folder that an earlier command left, it always puts the partition on the disk first, and after the removal too.
- Where a removal fails part way, it still puts what was removed on the disk, and then returns the error.
- Each time it calls syncfs and then fsync: on vfat syncfs writes everything but sends no cache flush to the drive, and the fsync does. Its cost was a few milliseconds in a VM.

After a cut that came just after an update was staged, until our own update command does it for you (task T265):

- A cut after `bootc switch` or `bootc upgrade` returned: the machine starts on the image it ran; the update is not applied. Its entry stays in `loader/entries.staged`, whole, with its UKI under `EFI/Linux/bootc`. The next `bootc switch` or `bootc upgrade` removes them and stages the update again (updates test P-a).
- A cut while bootc was still staging, before it returned, may leave an empty staged entry (not measured with the patch; it is what bootc as built left after every such cut). Then every bootc command is refused. `bootc status` says:

      error: Status: Getting composefs deployment status: Getting composefs deployment status: Listing bootloader entries: Getting sorted Type1 boot entries: Parsing bls config: Missing 'version' value

  and `bootc switch`, `bootc upgrade` and `bootc rollback` end their message the same way. As root, this clears it, and the update can then be run again:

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

The same stick image as a second disk of a QEMU or UTM VM with UEFI (and a TPM, swtpm for QEMU), with a blank disk of at least 24 GiB to install onto. On an Apple Silicon Mac the VM is aarch64; **not yet available:** a published aarch64 image (today, see [mac-vm.md](mac-vm.md)).

## 9. When it goes wrong

- The stick starts again instead of the disk: remove the stick, or pick the disk in the boot menu.
- The firmware does not start the stick or the disk: Secure Boot may be on (section 3); the firmware may also be set to start only from certain devices or in legacy (BIOS) mode, which our image does not support.
- No account `dev`, and the machine area fails: the area was made with the machine's TPM, and the TPM is now off in the firmware or was cleared. Switch it back on. (A machine that never had a TPM does not fail this way: see section 2.)
- `rouge-install` says the image cannot be read: no network, or the name does not exist; nothing was written. `--from-self` needs no network.
- `rouge-install` says the signatures on a partition cannot be read: an earlier run may have been stopped while erasing. Check the disk's serial, then run the command it names and start again.
- `rouge-install` calls a partition a member of a storage set (LVM, RAID, or a LUKS encrypted volume, even a closed one): it does not erase such a disk. If you mean to erase it, check the disk's serial, clear that partition by hand with `wipefs --all` on it, and start again.
- `bootc upgrade` cannot find the image: the name the machine follows was removed; `bootc switch` to another.

## How it is tested

What the tests show, and no more.

The unit tests (`os/tests/rouge-install-unit.py`, in the lint jobs) give the command's decisions facts and check the verdicts: the kind of device, from sysfs trees shaped as the kernel makes them (a SATA disk, NVMe with and without native multipath, virtio, eMMC: erased; device mapper, RAID, loop, zram, nbd, optical, eMMC boot areas, a disk name with no device or made of another disk, a name of no known kind, a partition: refused); 4096-byte sectors; each refusal of the list above, swap and storage-set signatures included; the description taken again, fact by fact; the image's digest from a manifest or an index, and the copied image's digest, architecture and bootc label; the key files' limits and the keys' contents; the new partition table, the root ending at the disk's last whole MiB.

Updates tests I1 to I3 (`os/tests/updates.py --install`, workflow `updates`, x86_64 under KVM, OVMF and swtpm), with images served from a registry on the test machine, not from GHCR. The TEST image is the installer; three blank NVMe disks, filled at both ends with known data.

- I1, the refusals: each case's set-up is checked on its own, and a case passes only when `rouge-install` itself ran and refused with its own reason and status. The disk the system runs from (by name and by a device node made for it), a partition, a disk 1 MiB under 24 GiB, no terminal, an old flag, a local name to follow, an image that does not exist, a private key, a key file that is a pipe, a mounted file system, a btrfs and a vfat each mounted only in another mount namespace (the vfat seen only by the exclusive open), a loop device over a partition and that loop device as the target, device mapper over a partition and that device as the target; then a wrong name typed and end of input at the question. Every target's whole-disk hash is unchanged after them all.
- I1, the installs: one from the registry, which must show the registry's digest and ask the question, and one of the installer's own image with the VM's network card cut, both onto disks of 24 GiB, the smallest the command accepts. The second runs on a terminal that is closed 25 s after the answer, as a dropped SSH connection closes it: it must go on to the end, leave `Installed on` with the installer's composefs digest in the journal, and exit only then (status 129, the hang-up it held). The installer's full mount table and its loop devices are the same before and after (a mount of the installer's own ESP by systemd's automount on `/boot`, which any reader of `/boot` triggers, is listed apart and not counted), and no work folder is left.
- I2, the first disk alone, Secure Boot on: it runs image `ours` with the manifest digest the registry's layout gives for it (read on the test machine, not from the VM), follows its name, its root fills the disk, the machine area opens, its ESP's key file holds exactly the key given, and SSH as root with only that key (no agent) succeeds; `dev` is signed in with its folder open, and the root's free space at that moment is recorded; then `bootc upgrade` stages the image at its name (the layout's digest for it) and runs it after a restart, and `bootc rollback` brings the first back.
- I3, the second disk alone, Secure Boot off: it runs the installer's own image (its composefs digest, read on the installer before the install; a missing digest fails), follows its name and fills its disk.

The lint job checks that the TEST image carries `rouge-install`; `os/files/product-absent` lists its element, so a product image that would carry it fails before the build.

Updates tests P (`os/tests/updates.py --cuts 2,3,3`, workflow `updates`, x86_64 under KVM, OVMF with Secure Boot and swtpm; task T270), on the installed TEST image and one image to update to. Each criterion was first seen failing with bootc as built, in trial runs 50719866113 and 50730660452:

- P-b: 3 power cuts 2 to 5 s after `bootc rollback`. Each time the machine starts on the image the rollback chose, and `bootc status` works.
- P-c: 3 resets from inside the machine, 0.3 to 1.5 s after bootc's finalize began at an update restart. Each time the machine starts, on the new image when the cut came after the finalize, and `bootc status` works.
- P-a: 2 power cuts 1 to 5 s after `bootc switch`. Each time the machine starts, on the image it ran, and `bootc status` works. The partition's check at start must find no file without its name and no freed cluster, and the staged entries left behind must be whole. After the last cut, the next `bootc switch` must work and stage whole entries in their place.
