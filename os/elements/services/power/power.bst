# rouge-power, the unprivileged per-user power and brightness session service
# (task T601, D300; os/services/power/README.md): runs as the signed-in person,
# started by rouge-compositor from /usr/share/rouge/shell.d/rouge-power.shell
# so it receives ext_idle_notifier_v1 v2 on WAYLAND_SOCKET, and serves
# com.rougeos.Power over $XDG_RUNTIME_DIR/rouge-power/power.
#
# Hardware-agnostic: no maker profiles are embedded or installed here. Hardware
# variants drop their declarative JSON profiles under
# /usr/share/rouge/variants/<variant>/power/.
#
# Cargo's [profile.release] strips symbols itself (strip = "symbols",
# debug = false), so BuildStream's debug-split step is disabled
# (strip-binaries: ''). TEST/dev image only (oci/test/stack.bst);
# os/files/product-absent keeps it out of every product image for now.
kind: manual

sources:
- kind: local
  path: services/power
  directory: services/power
- kind: local
  path: peer
  directory: peer
- kind: cargo-vendor
  manifest: services/power/Cargo.toml

  ref: 78a04a374bfa793dc0dd50faac8fd0b3fb57699992c05b5791af64924d9eb0df
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/power
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst

environment:
  CARGO_HOME: '%{build-root}/.cargo-home'
  MAXJOBS: '%{max-jobs}'

environment-nocache:
- MAXJOBS

variables:
  strip-binaries: ''
  name: rouge-power
  shelldir: '%{datadir}/rouge/shell.d'
  sharedir: '%{datadir}/%{name}'
  licensedir: '%{datadir}/licenses/%{name}'

config:
  build-commands:
  - cargo build --release --frozen --offline --manifest-path services/power/Cargo.toml --jobs "${MAXJOBS}"
  # Run all 38 build-sandbox-compatible tests offline. Skip only the 3 tests
  # invoking `systemd-run --user` and the 5 tests spawning a private
  # `dbus-broker-launch` bus (BuildStream's minimal Rust build sandbox mounts
  # /run and /etc read-only without a systemd user manager, journal socket, or
  # /etc/passwd; all 46 tests run on a full Linux host / booted system).
  - >-
    cargo test --release --frozen --offline --manifest-path services/power/Cargo.toml --jobs "${MAXJOBS}" --
    --skip point_03_second_instance_waits_2s_exits_nonzero_without_touching_socket
    --skip subscriber_disconnect_releases_slots_and_caps_at_8
    --skip live_rouge_peer_unix_socket_allow_and_refuse
    --skip point_17_duplicate_name_owner_changed_is_noop_and_restart_reclaims
    --skip point_21_logind_absent_at_start_and_restart_reconnects_and_writes_once
    --skip d_bus_disconnect_exits_service_loop_with_failure
    --skip dbus_signal_sender_verification_rejects_broadcast_and_unicast_spoofs
    --skip real_binary_zero_busy_spin_under_50ms_cpu_in_5s
  install-commands:
  - install -Dm755 services/power/target/release/rouge-power "%{install-root}%{libexecdir}/%{name}/rouge-power"
  - install -Dm644 services/power/rouge-power.shell "%{install-root}%{shelldir}/rouge-power.shell"
  - install -Dm644 services/power/com.rougeos.Power.varlink "%{install-root}%{sharedir}/com.rougeos.Power.varlink"
  # The licence of every crate in Cargo.lock: ours and each vendored one,
  # matching services/portal/portal.bst (writes INDEX and copies every licence
  # file without creating empty folders for crates that carry only the Cargo
  # license field, such as r-efi).
  - install -Dm644 services/power/LICENSE "%{install-root}%{licensedir}/LICENSE"
  - |
    set -eu
    v=.cargo-home/vendor
    out="%{install-root}%{licensedir}/crates"
    want=0; name=""; ver=""
    while IFS= read -r line; do
      case "$line" in
        '[[package]]') name=""; ver="" ;;
        'name = "'*) name=${line#name = \"}; name=${name%\"} ;;
        'version = "'*) ver=${line#version = \"}; ver=${ver%\"} ;;
        'source = '*)
          want=$((want + 1))
          [ -d "$v/$name-$ver" ] || { echo "licences: $name $ver is in the lock file but not vendored"; exit 1; } ;;
      esac
    done < services/power/Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0
    for d in "$v"/*/; do
      d=${d%/}; c=${d##*/}
      lic=""; lf=""; files=""
      while IFS= read -r l; do
        case "$l" in
          'license = "'*) [ -n "$lic" ] || { lic=${l#license = \"}; lic=${lic%\"}; } ;;
          'license-file = "'*) [ -n "$lf" ] || { lf=${l#license-file = \"}; lf=${lf%\"}; } ;;
        esac
      done < "$d/Cargo.toml"
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      case " $files " in *" ${lf##*/} "*) ;; *) [ -z "$lf" ] || [ ! -e "$d/$lf" ] || files="$files $lf" ;; esac
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      [ -z "$files" ] || mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done
    echo "licences: $have vendored crates, $want packages of the lock file besides ours, $n folders"
  # A crate that is built and brings no license text is given one by its line
  # in files/license-texts/index.d/power, or stops the build (T1730).
  - |
    set -eu
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    cargo tree --frozen --offline --manifest-path services/power/Cargo.toml -e normal,build \
      --prefix none --format '{p}|{l}' > compiled.raw
    bash license-texts/collect - compiled.raw services/power/Cargo.lock .cargo-home/vendor "%{install-root}%{licensedir}"
