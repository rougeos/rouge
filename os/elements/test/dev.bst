# TEST/dev IMAGE ONLY (task T216, os/docs/dev-image.md): the TEST image is
# also the development image. Its SSH server is on (keys only, host key kept
# in the machine area), root takes the SSH keys given to the machine when
# its disk or VM was made (a file on the ESP or an SMBIOS string; no key is
# in the image), and on a machine given a key the test account dev is made
# and signed in at every start. The product image has none of this; the
# lint job and integrity test PD check it.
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
  logindir: '%{indep-libdir}/systemd/logind.conf.d'

config:
  install-commands:
  - install -Dm755 rouge-dev "%{install-root}%{libexecdir}/rouge-test/dev/rouge-dev"
  - install -Dm644 -t "%{install-root}%{unitdir}" rouge-dev-keys.service rouge-dev-user.service
  - install -Dm644 sshd-rouge-dev.conf "%{install-root}%{unitdir}/sshd.service.d/50-rouge-dev.conf"
  - install -Dm644 -t "%{install-root}%{kargsdir}" 90-rouge-test-credentials.toml
  - install -Dm644 sshd_config-rouge-dev.conf "%{install-root}%{sysconfdir}/ssh/sshd_config.d/50-rouge-dev.conf"
  # No TEST or lab machine sleeps by itself (D430; files/idle-guard).
  - install -Dm644 -t "%{install-root}%{logindir}" 60-rouge-test-no-idle-sleep.conf
  - install -Dm644 -t "%{install-root}%{indep-libdir}/rouge/idle-times.d" 60-rouge-test.conf
