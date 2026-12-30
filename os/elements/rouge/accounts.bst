# The account service (spec 26, decision D134): user folders as LUKS2 images
# opened through libcryptsetup, the user records in the machine area, users
# made known to the system through systemd's user database interface, and
# its command-line client and PAM helper, in one Rust binary (os/accounts).
# systemd-homed is in the image (freedesktop-sdk's systemd) but never starts.
# License texts for: test/accounts-test-hook.bst
kind: manual

(@):
- include/accounts-sources.yml

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# For the unit tests of a folder's real LUKS2 header (below).
- freedesktop-sdk.bst:components/cryptsetup.bst

# libcryptsetup (loaded at run time), btrfs-progs, util-linux and
# linux-pam come with rouge/system.bst, which lists this element.
depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

variables:
  unitdir: '%{indep-libdir}/systemd/system'
  licensedir: '%{datadir}/licenses/rouge-accounts'

config:
  build-commands:
  - cargo build --release --frozen --jobs "${MAXJOBS}"
  # The crate's unit tests (the crash and recovery ones spec 26 leans on),
  # here only: test/accounts-test-hook.bst builds the same crate with a
  # feature and does not run them again. Those that need root, dm-crypt or
  # btrfs are ignored by the tests themselves. Those that need only
  # libcryptsetup fail here if it cannot be loaded, instead of being skipped.
  - ROUGE_NEED_CRYPTSETUP=1 cargo test --release --frozen --jobs "${MAXJOBS}"
  install-commands:
  - install -Dm755 target/release/rouge-accounts "%{install-root}%{bindir}/rouge-accounts"
  - install -Dm644 -t "%{install-root}%{unitdir}" own/rouge-accounts.service own/rouge-accounts-ending@.service own/rouge-reauth-agent@.service
  - install -d "%{install-root}%{unitdir}/multi-user.target.wants"
  - ln -s ../rouge-accounts.service "%{install-root}%{unitdir}/multi-user.target.wants/rouge-accounts.service"
  - install -Dm644 own/rouge-signin "%{install-root}%{sysconfdir}/pam.d/rouge-signin"
  - install -Dm644 own/rouge-lock.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-lock.conf"
  - install -Dm644 own/rouge-question.conf "%{install-root}%{indep-libdir}/sysusers.d/50-rouge-question.conf"
  # The session's variables (spec 04 section 9.3): for a sign-in through
  # PAM, and for the user's systemd manager (before Flatpak's 60-flatpak).
  - install -Dm644 own/rouge-session-env.conf "%{install-root}%{indep-libdir}/rouge/session-env.conf"
  - install -Dm755 own/50-rouge-session "%{install-root}%{indep-libdir}/systemd/user-environment-generators/50-rouge-session"
  # Two of those variables, alone, for the user's service manager itself
  # (the PAM lines in the initial script below; T213): taken from the same
  # file, so there is one list. Only the state and cache folders: with
  # XDG_CONFIG_HOME or XDG_DATA_HOME the manager would read units, drop-ins,
  # user.conf.d and environment.d from the person's folder (T255). Shell
  # built-ins only: the build sandbox has no grep or sed. Each name must be
  # there exactly once, in this order.
  - |
    set -f
    names=
    while IFS= read -r line; do
      set -- ${line}
      case "${1:-}" in
        XDG_STATE_HOME|XDG_CACHE_HOME)
          printf '%s\n' "${line}"
          names="${names} ${1}" ;;
      esac
    done < own/rouge-session-env.conf > manager-env.conf
    [ "${names}" = " XDG_STATE_HOME XDG_CACHE_HOME" ]
    install -Dm644 manager-env.conf "%{install-root}%{indep-libdir}/rouge/manager-env.conf"
  - |
    for u in systemd-homed systemd-homed-activate systemd-homed-firstboot; do
      install -Dm644 own/50-rouge-no-homed.conf "%{install-root}%{unitdir}/${u}.service.d/50-rouge-no-homed.conf"
    done
  # License texts (T1730): ours, and every vendored crate's, as
  # services/apps/apps.bst has them.
  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    for d in ../.vendored-crates/*/; do
      c=$(basename "$d")
      texts=0
      for f in "$d"*; do
        [ -f "$f" ] || continue
        b=$(basename "$f")
        case "$(printf '%s' "$b" | tr '[:upper:]' '[:lower:]')" in
          license*|licence*|copying*) texts=$((texts + 1)) ;;
          notice*) ;;
          *) continue ;;
        esac
        install -Dm644 "$f" "%{install-root}%{licensedir}/crates/$c/$b"
      done
      # One that carries the Cargo licence field alone, as r-efi does, has
      # that line kept in the place of a text, as services/disks/disks.bst
      # does.
      if [ "$texts" -eq 0 ]; then
        said=""
        while IFS= read -r l; do
          case "$l" in 'license = "'*) [ -n "$said" ] || said="$l" ;; esac
        done < "$d/Cargo.toml"
        [ -n "$said" ] || { echo "no licence text nor licence field in the crate $c" >&2; exit 1; }
        install -d "%{install-root}%{licensedir}/crates/$c"
        printf '%s\n' "$said" > "%{install-root}%{licensedir}/crates/$c/LICENSE-FIELD"
      fi
    done

# homed's PAM module out of the common PAM stack (spec 24 section 12, spec 26
# section 9). freedesktop-sdk's system-auth and password-auth (its
# components/linux-pam.bst, left unchanged) call pam_systemd_home first for
# every PAM login, which would reach homed directly. Run on the composed root
# when an image is made (fdsdk's prepare-image.sh runs the initial scripts).
# homed's units are not enabled either: rouge/presets.bst names none of them.
public:
  initial-script:
    script: |
      #!/bin/sh
      set -eu
      sysroot="${1}"
      for f in system-auth password-auth; do
        p="${sysroot}/etc/pam.d/${f}"
        if [ -f "${p}" ]; then
          sed -i '/pam_systemd_home\.so/d' "${p}"
          if grep -q pam_systemd_home "${p}"; then exit 1; fi
        fi
      done
      # XDG_STATE_HOME and XDG_CACHE_HOME for the user's service manager
      # itself (task T213, os/docs/service.md): without them it puts a user
      # unit's StateDirectory= and CacheDirectory= under ~/.local, which the
      # folder's root does not allow (D25), and the unit fails
      # (238/STATE_DIRECTORY). Not XDG_CONFIG_HOME or XDG_DATA_HOME, on
      # purpose: with them the manager would read units, drop-ins,
      # user.conf.d and environment.d from ~/config/xdg (tried, T255); without
      # them it looks in ~/.config and ~/.local, which cannot exist, so it
      # reads nothing from the person's folder, as before. ConfigurationDirectory=
      # in a user unit then fails (241). The units' own variables
      # (50-rouge-session) do not change. People only (UID_MIN to UID_MAX of login.defs):
      # root's manager and nobody's keep their own. freedesktop-sdk's file is
      # copied as it is, with the two lines added at its end: so it must end
      # in a newline, and no session line before them may end the stack
      # (sufficient, or done or die in brackets), take in another file
      # (include or substack, whose lines could end it) or jump a number of
      # lines (which could land past our first line, on the second). Each is
      # checked.
      src="${sysroot}/usr/lib/pam.d/systemd-user"
      dst="${sysroot}/etc/pam.d/systemd-user"
      env="${sysroot}/usr/lib/rouge/manager-env.conf"
      if [ ! -f "${src}" ] || [ -e "${dst}" ] || [ ! -f "${env}" ]; then exit 1; fi
      if [ -n "$(tail -c 1 "${src}")" ]; then echo "systemd-user: no final newline" >&2; exit 1; fi
      if grep -Eq '^[[:space:]]*-?session[[:space:]]+(sufficient|\[[^]]*=(done|die))' "${src}"; then
        echo "systemd-user: a session line that ends the stack" >&2; exit 1
      fi
      if grep -Eq '^[[:space:]]*-?session[[:space:]]+(include|substack)([[:space:]]|$)' "${src}"; then
        echo "systemd-user: a session line that takes in another file" >&2; exit 1
      fi
      if grep -Eq '^[[:space:]]*-?session[[:space:]]+\[[^]]*=[[:space:]]*[0-9]' "${src}"; then
        echo "systemd-user: a session line that jumps a number of lines" >&2; exit 1
      fi
      {
        cat "${src}"
        echo "session  [success=ignore default=1] pam_succeed_if.so quiet uid >= 1000 uid <= 60000"
        echo "session  required   pam_env.so readenv=0 user_readenv=0 conffile=/usr/lib/rouge/manager-env.conf"
      } > "${dst}"
      chmod 644 "${dst}"
