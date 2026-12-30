# rouge-update, the system's one update command (tasks T262 and T265, D185):
# what the update needs free, that room asked of the account service, then
# bootc. People, Settings and the timer use it; see files/update/rouge-update.
# In the product image and so in the TEST image; listed by rouge/system.bst.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/update

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

# skopeo comes with rouge/bootc.bst; the account service with
# rouge/accounts.bst (rouge-update goes on without it).
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
- freedesktop-sdk.bst:components/python3.bst
- rouge/bootc.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'

config:
  install-commands:
  - install -Dm755 rouge-update "%{install-root}%{bindir}/rouge-update"
  # The version helper (D194, task T325), which rouge-update imports from here.
  - install -Dm644 rouge_version.py "%{install-root}%{indep-libdir}/rouge/update/rouge_version.py"
  # The signing key of a generation and its withdrawal (D440, task T1937).
  - install -Dm644 rouge_signer.py "%{install-root}%{indep-libdir}/rouge/update/rouge_signer.py"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-update-keys.service
  # The notices that withdraw a signing key (os/files/update/dbx/README): the
  # folder, and whatever *.auth it holds.
  - install -d "%{install-root}%{indep-libdir}/rouge/update/dbx"
  - for f in dbx/*.auth; do if [ -e "$f" ]; then install -m644 -t "%{install-root}%{indep-libdir}/rouge/update/dbx" "$f"; fi; done
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-update.service rouge-update.timer rouge-update-then.service
  # The versions no computer may skip (task T1489): sealing reads this copy.
  - install -Dm644 steps "%{install-root}%{indep-libdir}/rouge/update/steps"
  # A version on trial (spec 08): the check, its deadline and the going back.
  # The check is a requirement of boot-complete.target; the others are enabled
  # by rouge/presets.bst. systemd-bless-boot.service takes the counter off; its
  # command is ours (`rouge-update boot good`), for what FAT needs.
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-boot-check.service rouge-boot-fallback.service rouge-boot-deadline.service rouge-boot-deadline.timer
  - install -Dm644 50-rouge-boot-good.conf "%{install-root}%{unitdir}/systemd-bless-boot.service.d/50-rouge-boot-good.conf"
  - install -Dm755 rouge-boot-deadline "%{install-root}%{libexecdir}/rouge/boot-deadline"
  - install -d "%{install-root}%{unitdir}/boot-complete.target.requires"
  - ln -s ../rouge-boot-check.service "%{install-root}%{unitdir}/boot-complete.target.requires/rouge-boot-check.service"
  # A start that fails in the running system (T1540): no shell; counted and
  # restarted, and what was written down removed after the next good start.
  - install -Dm755 rouge-boot-failed "%{install-root}%{libexecdir}/rouge/boot-failed"
  - install -Dm644 50-rouge-boot-failed.conf "%{install-root}%{unitdir}/emergency.service.d/50-rouge-boot-failed.conf"
  - install -Dm644 50-rouge-boot-failed.conf "%{install-root}%{unitdir}/rescue.service.d/50-rouge-boot-failed.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-boot-clear.service
  # A version on trial, or gone back to, where Windows starts by itself (T2351).
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-boot-start.service rouge-boot-restart.service
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-start-failed@.service
  # What starts by itself, as chosen in Settings (T2351).
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-start-choice@.service
