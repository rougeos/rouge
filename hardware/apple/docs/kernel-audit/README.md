# Apple Silicon Kernel Audit Log

This folder holds the commit-by-commit audit trace for `rougeos/linux-apple` (the Apple Silicon variant's kernel fork, [D195](../../../../decisions/D195-the-mac-kernel-lives-in-a-fork-of-our-own.md)).

Every time we rebase `rougeos/linux-apple` onto a newer `aurora-silicon/linux` base, we audit the upstream changes against official mainline Linux before pushing or pinning the new revision:

1. **Core-kernel line-by-line review**: inspect every change outside Apple-specific drivers (`security/`, `kernel/`, `mm/`, `fs/`, `net/`, `crypto/`, `init/`, `arch/arm64/`, `scripts/`, `Makefile`, `Kbuild`, `lib/`, `rust/`).
2. **Full-tree backdoor and supply-chain sweep**: scan every changed/added file (including drivers and Rust code) for unauthorized credential or privilege changes (`commit_creds`, `prepare_kernel_cred`, `CAP_*`, lockdown/module-signing bypasses), `call_usermodehelper`, covert sockets or netfilter hooks, `kprobe`/`ftrace`/`livepatch` hooks, world-writable device/sysfs/debugfs attributes, unprivileged arbitrary memory/DMA/MMIO exposure, opaque binary blobs, and build-time script hooks.
3. **Kconfig hardening**: explicitly disable experimental, debug, or unwanted `default y` features in `os/files/variants/apple/kernel/defconfig-fragment`.
4. **Incremental commit-by-commit trace**: the first audit covers the full mainline Linux 7.4 -> Aurora Beta tree (`87b69755cfd3..0039090a6437`) plus a commit-by-commit table of every non-merge commit in the `dist-7.4.0-aurora3..0039090a6437` delta; each future rebase appends one audit file covering the incremental upstream delta since the previous audited SHA.

## Verdict Legend

- **`keep`**: legitimate Apple Silicon hardware enablement, upstream-bound fix, KUnit test, or CI/metadata file with no security regression.
- **`disable-by-kconfig`**: audited clean of backdoors, but experimental or broad-surface; explicitly disabled (`is not set`) in Rouge's kernel config until separately approved.
- **`watch`**: legitimate change carrying operational or hygiene considerations noted in the audit summary.
- **`drop`**: rejected or superseded commit (not carried).

## Audit Index

| Audit file | Mainline base | Upstream target | Scope | RED | YELLOW |
| --- | --- | --- | --- | ---: | ---: |
| [7.4.0-aurora-beta.md](7.4.0-aurora-beta.md) | `87b69755cfd3` (Linux 7.4) | `0039090a6437` (Aurora Beta `main`) | Full baseline tree audit + 240 delta commits (`c9eed8d04a73..0039090a6437`) + 42 carried commits | 0 | 5 |
| [7.4.0-aurora-20261227.md](7.4.0-aurora-20261227.md) | `87b69755cfd3` (Linux 7.4) | `9a4bffc4757b` (Aurora `main`, PR #8570) | Incremental delta (`0039090a6437..9a4bffc4757b`, 926 non-merge commits) + 46 carried commits overlap | 0 | 0 |
| [7.4.0-aurora-20261228.md](7.4.0-aurora-20261228.md) | `87b69755cfd3` (Linux 7.4) | `7aeb0afd7ccd` (Aurora `main`, PR #8383) | Incremental delta (`9a4bffc4757b..7aeb0afd7ccd`, 144 non-merge commits) + 47 carried commits overlap | 0 | 0 |
| [7.4.0-aurora-20261228b.md](7.4.0-aurora-20261228b.md) | `87b69755cfd3` (Linux 7.4) | `b9f347a8018c` (Aurora `main`, PR #8899) | Incremental delta (`7aeb0afd7ccd..b9f347a8018c`, 53 non-merge commits) + 48 carried commits overlap | 0 | 0 |
