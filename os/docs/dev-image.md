# The development image

Task T216, brick 2b of [the OS plan](../../specs/os-plan.md). The owner, 2026-12-18: "We'll also need dev variants of our images, with maybe built-in ssh access from baked-in public keys so that we can connect agents right away + a preconfigured user and other things like that."

What it gives: a machine or VM that an agent or a person reaches over SSH from its first start, with no step in between, and on which the test account `dev` is already signed in.

## The TEST image is the development image

There is no new image. The TEST image (`oci/test/image.bst`, artifact `rouge-test`, published as `ghcr.io/rougeos/rouge-dev` for both architectures and as `ghcr.io/rougeos/rouge-lab:<commit>`) carries the door, through one element, `test/dev.bst`. Why:

- A variant would be one more image to compose, export, seal and test in every run, for a difference of five small files.
- The TEST image already logs root in on every console; whoever can reach a dev machine's console is root already. The door adds no power that the TEST image does not already hand to anyone at the machine.
- No existing test needs the SSH server off. The tests that a signed-in account would disturb (the account service's stress and space tests, the start-up times of S1, M1's own test user) are kept as they were: the account is made and signed in only on a machine that was given a developer key (below), and CI's other boots give none.

Its name says what it is: os-release's `VARIANT` (and so the console's banner, which names no version: `rouge-update status` and the boot menu do) is "TEST and development, root on the consoles, SSH by key"; its packages are `rouge-test` and `rouge-lab`, never the product's name; it is sealed with throwaway or the development TEST keys only (D133), which no product machine trusts. What a computer with this image takes from `rouge-dev` later has to be signed with a second kind of TEST key, which only this image trusts (`rouge/image-policy.bst`; [ci.md](ci.md), "The TEST/dev image's signature").

## How the key gets in

The image carries no key. Keys are given to the machine when its disk or VM is made:

| Where | How | What reads it |
| --- | --- | --- |
| **Any disk, the default** (a real machine, QEMU, Apple's Virtualization framework) | A plain file on the disk's ESP: `loader/credentials/rouge.dev.authorized_keys.cred`, public keys, one a line, written when the disk is made. It travels with the disk and needs nothing from the hypervisor | `rouge-dev-keys.service`, dev image only |
| A QEMU VM, as a convenience | SMBIOS type 11: `-smbios type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root=BASE64` (or `-fw_cfg name=opt/io.systemd.credentials/ssh.authorized_keys.root,file=KEYS`). Apple's Virtualization framework offers neither | systemd itself: `systemd-tmpfiles-setup` writes `/root/.ssh/authorized_keys` (`provision.conf`) |

Either path, or both, and `rouge.dev.authorized_keys` through SMBIOS too. The SSH server (`sshd.service`, enabled in `05-rouge-test.preset`) takes keys only: no password, no keyboard-interactive, root by key only (`/etc/ssh/sshd_config.d/50-rouge-dev.conf`).

How each of systemd's ways (systemd 261.5, freedesktop-sdk 26.08.6) fits our boot chain:

- **SMBIOS type 11 and QEMU's fw_cfg** are trusted by PID 1 on any machine that is not a container or a confidential VM. In a VM the hypervisor owns the machine anyway. On real hardware the strings come from the firmware, which nobody sets. Our kernel has `DMI_SYSFS` and `FW_CFG_SYSFS`. Not measured by systemd (OVMF measures the SMBIOS tables into PCR 1).
- **The kernel command line** (`systemd.set_credential=`) is closed: it is signed into our UKI, and under Secure Boot systemd-stub ignores a command line from the loader.
- **Files on the ESP** (`loader/credentials/*.cred`, and `*.efi.extra.d/*.cred` beside a UKI) are packed by systemd-stub into the initrd and measured into PCR 12; PID 1 puts them in `/run/credentials/@encrypted`, which services and generators only read through decryption. A plain-text file there is refused by every stock unit, and one under a name a stock unit imports makes that unit's credential setup fail (plain `ssh.authorized_keys.root.cred` would fail `systemd-tmpfiles-setup.service`). So the dev image reads its own name, `rouge.dev.authorized_keys`, which no stock unit imports, and nothing else from there.

In the product image the import is turned off: it carries `systemd.import_credentials=no` on its signed command line, and integrity test PC shows that none of the three ways applies there under Secure Boot; the TEST/dev image turns the import back on with a later `systemd.import_credentials=yes`. This rests on what os/docs/sealing.md section 2.6 lists (task T218): in a VM the host can turn the import back on, and on hardware it holds as far as Secure Boot's `db` holds only signers we trust. So the door's ESP file and the SMBIOS key work only on the TEST/dev image.

Is a plain file on the ESP acceptable for a dev image? Yes. It is public keys only, and whoever can write the ESP (someone at the machine, or root already) is root on a TEST image anyway, through its consoles. `rouge-dev keys` keeps only lines that are a public key with nothing before it (no `command=`/`from=` options), checked by `ssh-keygen`, and drops and counts the rest. The door is that one name, read by a unit that only the dev image has; the product image has neither the unit nor an SSH server (below).

"Baked-in public keys", the alternative the owner named: a list of keys built into the image. Costs: anyone who wants in needs their own image build; the published image would carry the lab's access with it; and a key list would have to come from somewhere other than a tracked file (the repository is public, and a key's comment often names a person). Kept instead, for the lab's disk only: `dev-seal.yml` writes the public keys in the `lab-signing` environment's variable `LAB_SSH_AUTHORIZED_KEYS` (type and key, comments dropped) to the ESP of the published lab disk. That variable does not exist yet; with none, the disk carries no key and `lab/ssh.sh install-key` puts one there once.

The machine starts to the sign-in screen (tasks T1306, T2326): Left and Right choose a person, then their password and Return. The test account `dev` signs in there with its published password. On a new computer the first start's setup comes in its place ([setup.md](setup.md)), but not on a machine given a developer's key.

A desktop begun there starts as the product's does: locked but for that sign-in. While it is locked, a round button beside the bar (Sign In as Someone Else) leads to the sign-in screen, and from there to another person, each with their own password; the product image does not have this yet (T1940). So a lock can be opened with the password alone, not over the compositor's control socket, and a desktop that crashed comes back locked. `rouge-session start` (below) still starts a desktop open; one started so takes no part in changing between people.

So no root console stands on the screen any more; root is reached over SSH, and on the serial line. To have the console in the sign-in screen's place, from the next start on: the credential `rouge.test.text-login`, for a real machine as a file of any content, `loader/credentials/rouge.test.text-login.cred` on the ESP (in a VM also through SMBIOS). The image's own tests start their machines so (`os/tools/vmtest.py`), but for those of the sign-in screen and the setup.

## The host key

The SSH server's host key is kept in the machine area (`/var/lib/rouge/area/dev/ssh_host_ed25519_key`): the encrypted image on the disk's `@machine` subvolume, opened at every start with a secret derived from this machine's TPM (spec 04 sections 1.3 and 3.6). `rouge-dev host-key` (the SSH server's `ExecStartPre`) makes it at the first start and copies it to `/run/rouge-dev` at every start. Only on a machine given a key: the TEST image's other boots in CI get a key for that start only and write nothing to their machine area (the account tests check what the area holds). So the key is the same at every start of a disk on the same TPM, and a new disk, a cleared TPM or a VM started with a new TPM state gives a new one. Without a machine area (no TPM) the key lasts one start, and the console says so.

How a client learns it: the console shows `rouge-dev: SSH host key SHA256:... (ED25519)` at every start of a machine given a key (and the journal at every start), to compare with; tools record it at the first connection (`StrictHostKeyChecking=accept-new` in a known-hosts file of their own) and refuse a change after that. `lab/ssh.sh` does this (`lab/ssh.sh forget` after a new disk); integrity test D1 checks the key strictly across a restart.

## The test account

`dev`, password `rouge-dev` (it is written here on purpose), an administrator, display name "Developer (TEST/dev image)". On a machine given a developer key, `rouge-dev-user.service` makes it at the first start if it is missing, signs it in at every start (its folder is opened at `/home/dev`), and starts its user manager (`loginctl enable-linger dev`). So, as root over SSH:

**A text console without a network (T3146):** Ctrl+Alt+F3 (on a Mac's keyboard Fn+Control+Option+F3) shows a root shell of the computer itself, outside every environment, also where there is no network and nobody is signed in. Ctrl+Alt+F8 goes back to the desktop, or F9 with two people signed in; its first lines say so. `rouge-dev` starts it, only on a machine that was given a developer key. It asks for no password, also over a locked screen: whoever is at the keyboard of such a machine has all of it, as with the published password of `dev`.

On such a machine whoever is at the screen can bring any terminal forward, with Ctrl+Alt+F1 to F12 for one. Elsewhere which session is in front is changed by root alone, and the text console's own switch keys are off (task T1980). Both are given back when the account is made, by a polkit rule (`/etc/polkit-1/rules.d/05-rouge-dev-front.rules`) and the image's default console keymap.

- `systemd-run -M dev@ --user --wait -P CMD` runs a command in dev's user manager;
- T208's `rouge-session start dev` starts the graphical session (it needs only `/home/dev` open), with our compositor (`/usr/libexec/rouge-compositor`, since T301); `rouge-session start dev --compositor anvil` runs the TEST compositor instead, for that session; `rouge-session stop dev` ends it.
- `rouge-session start dev --scale 1.5` starts it at a display scale; `rouge-session scale dev` reads the scale and the way it is drawn, and `rouge-session scale dev [S | default] [exact | shrink]` changes either at run time (T352), so that the two ways of drawing a scale between whole numbers can be compared on a real screen (D208: `exact`, each app drawing at the exact scale, and `shrink`, everything drawn at 2 and the picture shrunk). `rouge-session --help` (or `-h`, anywhere) prints its usage. It is a development aid of the TEST image: it goes through our compositor's development control socket, as the user.
- The image holds a set of apps to open windows with (T299), and none opens a window by itself at sign-in (T3105). The set is Tasks, the demo, Files (the first app of ours in the image, built by `apps/files.bst`), Messages, a prototype, and a GTK dialog as a window of another toolkit. Every window is framed by the compositor, its frame drawn by the framework's painter. `/usr/libexec/rouge-dev/rouge-dev-app NAME` opens one from a terminal; the set is `/usr/lib/rouge/dev/apps.list`.
- **The development strip is not started** (T2744). It was a gray bar at the bottom of the screen with a button for each app of the set. It is still in the image: to bring it back on one computer, as root, and from the next session on, `install -D -m 644 /usr/share/rouge/dev/dev-strip.shell /etc/rouge/shell.d/dev-strip.shell`; removing that file takes it away again. Its piece says that it reserves space, and the session is ready only once that space counts, so a window opened then is placed above it (T351). The image's test G7 runs with it brought back this way.

Plainly: the folder's encryption protects nothing on a dev machine. The password is published here, and the folder is opened at every start without anyone typing it. That is the point of the image, and it is why the image is TEST-signed and never offered to a product machine.

## It cannot reach a product

- The product image has no SSH server running: `sshd.service` is off by our preset (`disable *`), and systemd's SSH generator is masked in every image (`/etc/systemd/system-generators/systemd-ssh-generator -> /dev/null`, `rouge/presets.bst`). Unmasked, it bound a socket-activated sshd at every boot on `/run/ssh-unix-local/socket` and, in a VM with vsock, on vsock port 22, and took more listening addresses (TCP included, credential `ssh.listen`) and keys for every user (`ssh.ephemeral-authorized_keys-all`). On the product it could not complete a login (no host keys), but it was a root daemon listening for nothing we use.
- The lint job (`base.yml`) fails if a product image has the dev element's units, script or sshd settings, an enable link for sshd, or the generator unmasked, and lists them in the TEST image.
- It also fails if a product image holds a path of `os/files/product-absent`, or a unit, drop-in, environment file or script with a test option (`os/tools/product-absent image`, task T1915).
- Integrity test PD boots the sealed product image with key A given every way above (the ESP file; SMBIOS as `rouge.dev.authorized_keys`, `ssh.authorized_keys.root` and `ssh.ephemeral-authorized_keys-all`; and `ssh.listen=22`) and passes only if no SSH login succeeds and nobody is logged in automatically.

## Using it

**Anywhere: the published installer disk.** `rouge-dev-x86_64.raw.zst` and `rouge-dev-aarch64.raw.zst` in the Release `rouge-dev`, following `ghcr.io/rougeos/rouge-dev:latest` ([install.md](install.md)): start it, put your key on its ESP, and install with `rouge-install`.

**On a Mac, from a CI run: a raw aarch64 disk with one's key, for QEMU or Apple's Virtualization framework (VZ).** `os/tools/mac-vm` downloads, seals, installs and writes the key to the ESP ([mac-vm.md](mac-vm.md)):

1. Pick a green base run of `main` (`os/tools/ci-wait latest main base.yml`); its artifact `image-aarch64` is the TEST/dev image.
2. `os/tools/mac-vm make RUN_ID [--size 32G] [--key ~/.ssh/id_ed25519.pub]`. It writes `build/mac-vm/disk.qcow2` with `build/mac-vm/ssh/id_ed25519.pub` (made if missing) and the keys of `--key` on the ESP. Sealed with throwaway TEST keys, deleted after: nothing checks them in a VM without Secure Boot.
3. For QEMU: `os/tools/mac-vm start`, then `os/tools/mac-vm ssh` (127.0.0.1:2290). Nothing is typed.
4. For VZ: `qemu-img convert -O raw build/mac-vm/disk.qcow2 disk.raw` (Homebrew's qemu; the copy stays sparse on APFS), and give `disk.raw` to VZ as a virtio block device with EFI boot and NAT networking; SSH to the address the guest takes (it prints it with `ip -4 -br addr` on its console, or read the host's DHCP leases).

Keep the TPM state with the disk where there is one (QEMU's swtpm folder, `build/mac-vm/tpm/`): the host key and the test account live in the machine area, which the TPM opens. A disk started on a new TPM gets a new host key, and its old machine area cannot be opened (below).

**A real disk.** Before the first start, put the public keys at `loader/credentials/rouge.dev.authorized_keys.cred` on its ESP; or, on a running machine reached another way, `lab/ssh.sh install-key` (or the same by hand). The file stays on the ESP across updates.

## With no TPM at all

VZ attaches no TPM unless asked, and those Macs have none. The dev image still starts and SSH still works: the key is on the ESP and the SSH server only *wants* the machine area. The machine ID is kept on `@machine` and is the same at every start (T260; [sealing.md](sealing.md) section 2.3), and nothing waits for a TPM the firmware says is not there. The machine area opens too, through the TEST/dev image's stand-in keeper `none` (T260; [sealing.md](sealing.md) section 5): its key is a file on `@machine`, so whoever has the disk has the area, and the area says so at every opening, a critical line on the console and in the journal (`WARNING: the machine area is NOT protected against anyone holding this disk`). So the test account is made and kept, and the SSH host key kept in the area is the same at every start. The product image has no such keeper: there, a machine without a TPM still gets no area (spec 04 section 3.6). The same disk later started with a TPM does not open its area (the machine chooses tpm2; the area was made by none) and says `made by none; tpm2 answers now`. Integrity test D3 starts two dev disks with no TPM and one of them again with a TPM, and checks the machine ID, the waits, the area, the account and the host key.

## Checks

- Integrity test D1 (group memory): start 1 with key A on the ESP and nothing typed, SSH answers; a password login is refused; `dev` is signed in and its user manager runs commands. Start 2, a new QEMU on the same disk and TPM with key B through SMBIOS: keys A and B both work against the host key recorded at start 1, and `dev` is signed in again.
- Integrity test D2 (recorded): what the boot does with credentials planted on the ESP from the running system (one sealed to the TPM with no PCR policy, one with the null key, one plain).
- Integrity test D3 (group memory): two disks with no TPM at all. The machine ID is the same at two starts of one disk and kept on `@machine`, root's alone; another disk has another; neither the machine ID nor the machine area waits 2 s or more; a kept ID that is not valid is refused and left as it is.
- Integrity test PD (group product): above.
- Update test F: `lab/update.sh` against a VM given the lab key through SMBIOS, which fails if any line had to be typed on the console.

## Later

- SSH straight in as `dev` (today: root, then `systemd-run -M dev@ --user` or `run0 -u dev`).
- A start under Apple's Virtualization framework itself checked (today: QEMU under HVF, and D3's start with no TPM on x86_64).
- A test account on a machine with no TPM: it needs a machine area that opens without one (spec 04 section 3.6).
- The finding in D2, for every image: see T216's log.
