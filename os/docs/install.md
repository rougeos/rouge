# Installing the TEST/dev image on a machine

How to put the TEST/dev image on a disk of your own, from a USB stick, and update it (task T214). Steps marked **not yet available** need an image that we publish, which is not done yet: until then a stick is made from a CI run's artifacts by someone with access to them.

Installing erases a whole disk. Read section 6 before you start, and keep any disk you care about disconnected while you install.

## 1. What you get

The TEST/dev image ([dev-image.md](dev-image.md)): root logged in on every console, an SSH server that takes keys only, and an account `dev` whose password is published (`rouge-dev`) and whose folder opens at every start. It is sealed with TEST keys, never the product's. Do not put anything personal on it.

## 2. What you need

- An x86_64 PC with UEFI and a TPM 2.0. Without a TPM the system starts, but no account can exist on it (no machine area: [dev-image.md](dev-image.md)).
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
2. Find the stick. Plug it in, then list the disks: Linux `lsblk -o NAME,SIZE,MODEL,SERIAL,TRAN,MOUNTPOINTS`, macOS `diskutil list external`. The stick is the one of its size and model that appeared when you plugged it in (`TRAN` usb); if in doubt, unplug it, list again, and see which one went away.
3. Unmount it: Linux `sudo umount /dev/STICK?*`, macOS `diskutil unmountDisk /dev/diskN`.
4. Write the image, checking that both steps succeed:
   - Linux: `zstd -d -c rouge-dev-x86_64.raw.zst | sudo dd of=/dev/STICK bs=4M conv=fsync status=progress` (with `set -o pipefail` in bash, the pipeline's status is that of both).
   - macOS: `zstd -d rouge-dev-x86_64.raw.zst -o rouge-dev.raw`, then `sudo dd if=rouge-dev.raw of=/dev/rdiskN bs=4m`, then `sync` and `diskutil eject /dev/diskN`.
   - Windows: decompress it, then use a disk writer that writes a raw image to a whole disk.
5. Optional: to reach the stick's system over SSH, put your SSH public key on its ESP (its first partition, label `EFI-SYSTEM`) at `loader/credentials/rouge.dev.authorized_keys.cred`, one key a line. Without it, use the console, where root is logged in.

Here `STICK` and `diskN` stand for the names you found in step 2; they are written so that a command copied as it is fails.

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
- Without `--from-self`, the image is pulled from `--follow` (or from `--from NAME`), and is checked to exist and to be for this machine's architecture before anything is written. `--from-self` installs the stick's own image without the network; the machine still follows `--follow` for its updates.
- `--ssh-key FILE`: a file of public keys (`type key [comment]`, one a line; a line with options, or a private key, is refused). They are read once, before the question, and written to the new disk's ESP: the installed machine's root accepts them over SSH, and the account `dev` is made and signed in at its first start ([dev-image.md](dev-image.md)). Copy your public key to the stick first (for example with `scp`).

What `rouge-install` checks, before anything is written: the disk is a whole disk; it is not the disk the system runs from (if that cannot be told, it refuses); nothing holds the disk or its partitions (it asks the kernel by opening each exclusively, and also refuses a mounted file system, swap, device mapper, a loop device, a device of a mounted btrfs); no partition is a member of a storage set (LVM, RAID, LUKS, a btrfs of several devices); the disk is at least 24 GiB; the image is there. It then shows the disk's model, size, serial, WWN, persistent names and partitions, and asks you to type the disk's name. Anything else stops it with nothing written. It runs only at a terminal.

After the answer, the disk is followed by its kernel sequence number, a number the kernel never gives another disk while the system runs: if the disk is unplugged or replaced, it stops. It lays the disk out as ours (a 1 GiB ESP and one btrfs partition), copies the image onto it and installs it with the stick's own bootc, which reads the image as data. In a VM this took 90 s from the stick's own image onto a 16 GiB disk (before the minimum was raised to 24 GiB).

If it stops before the end, it says what the disk holds at that point. Once the erasing has begun, the disk's earlier contents are gone; the disk will not start, or not as installed. Check that you are naming the same disk (its serial) before running it again; a new run erases it again.

Then `poweroff`, remove the stick, and start the machine.

## 7. Update

Updates are not automatic. As root:

- `bootc upgrade`, then `systemctl reboot`: fetches the image the machine follows and runs it after the restart; the previous one is kept.
- `bootc status`: what runs, what is staged, and the name followed.
- `bootc rollback`, then a restart: back to the previous image.
- `bootc switch NAME`: follow another name (a branch's or a commit's tag). bootc refuses a name whose image the machine already runs; give the name at install instead.

Not covered yet, on any disk: bootc asks for the whole compressed image free before it stages an update (2.0 GB today), however little it fetches, and a signed-in account's folder is given all the free space above a reserve of min(4 GiB, an eighth of the partition). When the compressed image grows past that reserve, the update is refused with "Insufficient free space" until task T262 lets the update ask the account service for room. The 24 GiB minimum gives a 3 GiB reserve.

## 8. In a VM

The same stick image as a second disk of a QEMU or UTM VM with UEFI (and a TPM, swtpm for QEMU), with a blank disk of at least 24 GiB to install onto. On an Apple Silicon Mac the VM is aarch64; **not yet available:** a published aarch64 image (today, see [mac-vm.md](mac-vm.md)).

## 9. When it goes wrong

- The stick starts again instead of the disk: remove the stick, or pick the disk in the boot menu.
- The firmware does not start the stick or the disk: Secure Boot may be on (section 3); the firmware may also be set to start only from certain devices or in legacy (BIOS) mode, which our image does not support.
- No account `dev`, and the machine area fails: the machine has no TPM, or it is off in the firmware.
- `rouge-install` says the image cannot be read: no network, or the name does not exist; nothing was written. `--from-self` needs no network.
- `bootc upgrade` cannot find the image: the name the machine follows was removed; `bootc switch` to another.

## How it is tested

What the tests show, and no more: updates tests I1 to I3 (`os/tests/updates.py --install`, workflow `updates`, x86_64 under KVM, OVMF and swtpm), with images served from a registry on the test machine, not from GHCR. The TEST image is the installer; three blank NVMe disks, filled at both ends with known data. Each refusal of the list above except swap ends with its own status and reason (swap and the storage-set signatures are covered by the unit tests, `os/tests/rouge-install-unit.py`, and were tried by hand in a VM), and every target's whole-disk hash is unchanged after them all; a wrong name typed and end of input at the question are refused. An install from the registry, typed at the console, and one of the installer's own image with the VM's network card cut, both onto disks of 24 GiB, the smallest the command accepts (one of 24 GiB less 1 MiB is refused). The first disk alone, Secure Boot on, with `dev` signed in: it runs the image it was installed from, follows its name, its root fills the disk, the machine area opens, its ESP holds the key given and SSH as root accepts that key, `bootc upgrade` runs the image at its name, and `bootc rollback` brings the first back. The second disk alone, Secure Boot off: it runs the installer's own image and fills its disk. The lint jobs check that no product image carries `rouge-install`.
