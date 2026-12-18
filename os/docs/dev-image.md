# The development image

Task T216, brick 2b of [the OS plan](../../specs/os-plan.md). The owner, 2026-12-18: "We'll also need dev variants of our images, with maybe built-in ssh access from baked-in public keys so that we can connect agents right away + a preconfigured user and other things like that."

What it gives: a machine or VM that an agent or a person reaches over SSH from its first start, with no step in between, and on which the test account `dev` is already signed in.

## The TEST image is the development image

There is no new image. The TEST image (`oci/test/image.bst`, artifact `rouge-test`, the lab's `ghcr.io/rougeos/rouge-lab:lab`) carries the door, through one element, `test/dev.bst`. Why:

- A variant would be one more image to compose, export, seal and test in every run, for a difference of five small files.
- The TEST image already logs root in on every console; whoever can reach a dev machine's console is root already. The door adds no power that the TEST image does not already hand to anyone at the machine.
- No existing test needs the SSH server off. The tests that a signed-in account would disturb (the account service's stress and space tests, the start-up times of S1, M1's own test user) are kept as they were: the account is made and signed in only on a machine that was given a developer key (below), and CI's other boots give none.

Its name says what it is: os-release's `VARIANT` (and so the console's banner) is "TEST and development, root on the consoles, SSH by key"; its packages are `rouge-test` and `rouge-lab`, never the product's name; it is sealed with throwaway or lab TEST keys only (D133), which no product machine trusts.

## How the key gets in

The image carries no key. Keys are given to the machine when its disk or VM is made:

| Where | How | What reads it |
| --- | --- | --- |
| A VM (QEMU) | SMBIOS type 11: `-smbios type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root=BASE64` (or `-fw_cfg name=opt/io.systemd.credentials/ssh.authorized_keys.root,file=KEYS`) | systemd itself: `systemd-tmpfiles-setup` writes `/root/.ssh/authorized_keys` (`provision.conf`) |
| A real disk | A plain file on the ESP: `loader/credentials/rouge.dev.authorized_keys.cred`, public keys, one a line | `rouge-dev-keys.service`, dev image only |

Either path, or both, and `rouge.dev.authorized_keys` through SMBIOS too. The SSH server (`sshd.service`, enabled in `05-rouge-test.preset`) takes keys only: no password, no keyboard-interactive, root by key only (`/etc/ssh/sshd_config.d/50-rouge-dev.conf`).

How each of systemd's ways (systemd 261.5, freedesktop-sdk 26.08.6) fits our boot chain:

- **SMBIOS type 11 and QEMU's fw_cfg** are trusted by PID 1 on any machine that is not a container or a confidential VM. In a VM the hypervisor owns the machine anyway. On real hardware the strings come from the firmware, which nobody sets. Our kernel has `DMI_SYSFS` and `FW_CFG_SYSFS`. Not measured by systemd (OVMF measures the SMBIOS tables into PCR 1).
- **The kernel command line** (`systemd.set_credential=`) is closed: it is signed into our UKI, and under Secure Boot systemd-stub ignores a command line from the loader.
- **Files on the ESP** (`loader/credentials/*.cred`, and `*.efi.extra.d/*.cred` beside a UKI) are packed by systemd-stub into the initrd and measured into PCR 12; PID 1 puts them in `/run/credentials/@encrypted`, which services and generators only read through decryption. A plain-text file there is refused by every stock unit, and one under a name a stock unit imports makes that unit's credential setup fail (plain `ssh.authorized_keys.root.cred` would fail `systemd-tmpfiles-setup.service`). So the dev image reads its own name, `rouge.dev.authorized_keys`, which no stock unit imports, and nothing else from there.

Is a plain file on the ESP acceptable for a dev image? Yes. It is public keys only, and whoever can write the ESP (someone at the machine, or root already) is root on a TEST image anyway, through its consoles. `rouge-dev keys` keeps only lines that are a public key with nothing before it (no `command=`/`from=` options), checked by `ssh-keygen`, and drops and counts the rest. The door is that one name, read by a unit that only the dev image has; the product image has neither the unit nor an SSH server (below).

"Baked-in public keys", the alternative the owner named: a list of keys built into the image. Costs: anyone who wants in needs their own image build; the published lab image would carry the lab's access with it; and a key list would have to come from somewhere other than a tracked file (the repository is public, and a key's comment often names a person). Kept instead, for the lab's disk only: `lab.yml` writes the public keys in the `lab-signing` environment's variable `LAB_SSH_AUTHORIZED_KEYS` (type and key, comments dropped) to the ESP of the published lab disk. That variable does not exist yet; with none, the disk carries no key and `lab/ssh.sh install-key` puts one there once.

## The host key

The SSH server's host key is kept in the machine area (`/var/lib/rouge/area/dev/ssh_host_ed25519_key`): the encrypted image on the disk's `@machine` subvolume, opened at every start with a secret derived from this machine's TPM (spec 04 sections 1.3 and 3.6). `rouge-dev host-key` (the SSH server's `ExecStartPre`) makes it at the first start and copies it to `/run/rouge-dev` at every start. So the key is the same at every start of a disk on the same TPM, and a new disk, a cleared TPM or a VM started with a new TPM state gives a new one. Without a machine area (no TPM) the key lasts one start, and the console says so.

How a client learns it: the console shows `rouge-dev: SSH host key SHA256:... (ED25519)` at every start of a machine given a key (and the journal at every start), to compare with; tools record it at the first connection (`StrictHostKeyChecking=accept-new` in a known-hosts file of their own) and refuse a change after that. `lab/ssh.sh` does this (`lab/ssh.sh forget` after a new disk); integrity test D1 checks the key strictly across a restart.

## The test account

`dev`, password `rouge-dev` (it is written here on purpose), an administrator, display name "Developer (TEST/dev image)". On a machine given a developer key, `rouge-dev-user.service` makes it at the first start if it is missing, signs it in at every start (its folder is opened at `/home/dev`), and starts its user manager (`loginctl enable-linger dev`). So, as root over SSH:

- `systemd-run -M dev@ --user --wait -P CMD` runs a command in dev's user manager;
- T208's `rouge-session start dev` starts the graphical session (it needs only `/home/dev` open).

Plainly: the folder's encryption protects nothing on a dev machine. The password is published here, and the folder is opened at every start without anyone typing it. That is the point of the image, and it is why the image is TEST-signed and never offered to a product machine.

## It cannot reach a product

- The product image has no SSH server running: `sshd.service` is off by our preset (`disable *`), and systemd's SSH generator is masked in every image (`/etc/systemd/system-generators/systemd-ssh-generator -> /dev/null`, `rouge/presets.bst`). Unmasked, it bound a socket-activated sshd at every boot on `/run/ssh-unix-local/socket` and, in a VM with vsock, on vsock port 22, and took more listening addresses (TCP included, credential `ssh.listen`) and keys for every user (`ssh.ephemeral-authorized_keys-all`). On the product it could not complete a login (no host keys), but it was a root daemon listening for nothing we use.
- The lint job (`base.yml`) fails if a product image has the dev element's units, script or sshd settings, an enable link for sshd, or the generator unmasked, and lists them in the TEST image.
- Integrity test PD boots the sealed product image with key A given every way above (the ESP file; SMBIOS as `rouge.dev.authorized_keys`, `ssh.authorized_keys.root` and `ssh.ephemeral-authorized_keys-all`; and `ssh.listen=22`) and passes only if no SSH login succeeds and nobody is logged in automatically.

## Using it

**A VM.** Give the key through SMBIOS, forward a port, keep the TPM state with the disk (the host key and the test account live in the machine area, which the TPM opens):

```
-smbios type=11,value=io.systemd.credential.binary:ssh.authorized_keys.root=$(base64 < key.pub | tr -d '\n')
-netdev user,id=n0,hostfwd=tcp:127.0.0.1:2222-:22 -device virtio-net-pci,netdev=n0
swtpm socket --tpm2 --tpmstate dir=DISK.tpm ...     (the same folder at every start)
```

then `ssh -p 2222 root@127.0.0.1`. Checked in CI on x86_64 (integrity test D1, update test F); the same arguments are expected to work on aarch64 (`-machine virt` with edk2 takes SMBIOS through fw_cfg), not yet checked there.

**A real disk.** Before the first start, put the public keys at `loader/credentials/rouge.dev.authorized_keys.cred` on its ESP; or, on a running machine reached another way, `lab/ssh.sh install-key` (or the same by hand). The file stays on the ESP across updates.

## Checks

- Integrity test D1 (group memory): start 1 with key A on the ESP and nothing typed, SSH answers; a password login is refused; `dev` is signed in and its user manager runs commands. Start 2, a new QEMU on the same disk and TPM with key B through SMBIOS: keys A and B both work against the host key recorded at start 1, and `dev` is signed in again.
- Integrity test D2 (recorded): what the boot does with credentials planted on the ESP from the running system (one sealed to the TPM with no PCR policy, one with the null key, one plain).
- Integrity test PD (group product): above.
- Update test F: `lab/update.sh` against a VM given the lab key through SMBIOS, which fails if any line had to be typed on the console.

## Later

- SSH straight in as `dev` (today: root, then `systemd-run -M dev@ --user` or `run0 -u dev`).
- The same door checked on aarch64 in CI, and the Mac VM tool (T209) using it.
- The finding in D2, for every image: see T216's log.
