# TEST/dev IMAGE ONLY (task T216, os/docs/dev-image.md): the TEST image is
# also the development image. Its SSH server is on (keys only, host key kept
# in the machine area), root takes the SSH keys given to the machine when
# its disk or VM was made (a file on the ESP or an SMBIOS string; no key is
# in the image), and on a machine given a key the test account dev is made
# and signed in at every start. The product image has none of this; the
# lint job and integrity test PD check it.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/test-dev

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst

variables:
  strip-binaries: ''
  unitdir: '%{indep-libdir}/systemd/system'
  kargsdir: '%{indep-libdir}/bootc/kargs.d'

config:
  install-commands:
  - install -Dm755 rouge-dev "%{install-root}%{libexecdir}/rouge-test/dev/rouge-dev"
  - install -Dm644 -t "%{install-root}%{libexecdir}/rouge-test/dev" 05-rouge-dev-front.rules console-issue
  - install -Dm644 60-rouge-dev-console.conf "%{install-root}%{unitdir}/getty@tty3.service.d/60-rouge-dev-console.conf"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-dev-keys.service rouge-dev-user.service
  - install -Dm644 sshd-rouge-dev.conf "%{install-root}%{unitdir}/sshd.service.d/50-rouge-dev.conf"
  - install -Dm644 -t "%{install-root}%{kargsdir}" 90-rouge-test-credentials.toml
  - install -Dm644 sshd_config-rouge-dev.conf "%{install-root}%{sysconfdir}/ssh/sshd_config.d/50-rouge-dev.conf"
  - |
    for u in rouge-screen.service rouge-screen@.service rouge-screen-late.service rouge-screen-ended.service; do
      install -Dm644 50-rouge-dev-no-setup.conf "%{install-root}%{unitdir}/$u.d/50-rouge-dev-no-setup.conf"
    done
  # No TEST or lab machine sleeps by itself (D430; files/idle-guard).
  - install -Dm644 -t "%{install-root}%{indep-libdir}/systemd/logind.conf.d" 60-rouge-test-no-idle-sleep.conf
