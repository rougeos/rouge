# The framework's native module, kit_node_host.node (kit/crates/node-host),
# with the renderer built in, and the design language's fonts (tasks T074,
# T257; kit/docs/proposals/framework-on-the-image.md, stage 1). TEST and dev
# images only (oci/test/stack.bst); the lint checks that no product image
# carries it.
#
# Built WITH the renderer's spell checking (kit's `hunspell` feature, named
# here rather than left to kit's defaults). Since the renderer's update of
# 2026-12-22 (T042, the renderer at 1ae1efae) its engine is the renderer's
# own `rune-hunspell`, declared MIT, from our fork; `spellbook` (MPL-2.0),
# which the owner had let ship unchanged (D211), is no longer compiled in.
# So no MPL-2.0 crate is: the licence step below fails the build on any
# MPL-2.0 or GPL-family crate with no permissive alternative. Cargo checks
# every vendored file against the lock file's checksums (a git crate's
# against its pinned commit), so a changed copy would not build.
#
# And with web views (`web`, T1662). On Linux the engine is a program of its
# own, in an extension that only an app with a web view names
# (delivery/web-engine.bst): nothing of Chromium is in the module or an image.
#
# And with the terminal control's engine (`terminal-engine`, T2811):
# libghostty-vt as rouge/libghostty-vt.bst builds it, linked into the module
# from its static library (KIT_VT_PREFIX and KIT_VT_LIBDIR,
# kit/crates/terminal-engine/build.rs). Without it the control draws a script
# and sends no keys. Its licence texts go where the module's others go.
#
# The dictionaries are not this element's: the checker reads the ones the
# image already carries from freedesktop-sdk (components/dictionaries.bst),
# with their own licences. What the renderer at the pinned commit does
# (rune-spell, linux.rs and lib.rs):
# - It looks for <name>.aff and <name>.dic pairs, in this order: $DICPATH,
#   $XDG_DATA_HOME/hunspell (or ~/.local/share/hunspell),
#   each $XDG_DATA_DIRS/hunspell, /usr/local/share/hunspell,
#   /usr/share/hunspell, /usr/share/myspell/dicts and /usr/share/myspell. On
#   our image only /usr/share/hunspell holds any: 160 pairs (seen in the
#   TEST image, 2026-12-21), under its cap of 256, mostly links into
#   /usr/share/locale/<language>/hunspell/ (en_US's are files there).
#   /usr/share/myspell is a link to it. The image's locale is en_US.UTF-8.
# - It opens one dictionary per language named by LANGUAGE (a list), then
#   LC_ALL, LC_MESSAGES and LANG; C and POSIX are skipped. It takes the exact
#   match, else the bare language, else any regional one of that language.
# - It adds en_US when none of those is English. So in a C or unset locale
#   it checks with en_US only. An app may choose others; at most 8
#   dictionaries and 64 MB are loaded at once.
# Removing /usr/share/hunspell, its links, or the locale folders they point
# into, or en_US, takes spell checking away.
#
# Sources: our repository at a pinned commit (kit/ lives outside os/, which
# is all that os/tools/bst sees), then the cargo-vendor source
# (docs/cargo-source.md), which vendors every crate of kit/Cargo.lock, the
# renderer's fork included, at fetch time and pins the tree by a digest.
# Moving the commit: `os/tools/bst source track kit/node-host.bst`.
#
# The module links only libc, libm and libgcc_s and has no text relocation, and
# on aarch64 loads on 16 KiB pages (the install step holds all three); the libraries below are
# loaded by name at run time (dlopen), so no link step finds them and each
# is named as a run-time dependency (T042, from the module built at
# 1ae1efae). On Linux the renderer draws through Vulkan only; with no
# usable adapter an app draws on the CPU path. Node is not needed to build
# it: Node-API's symbols are resolved when Node loads it.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 58d9383cfdfc28de9a6952fa34101462b42aafca
- kind: cargo-vendor
  manifest: kit/Cargo.toml
  ref: 565736f491b8b451e5789095d90b01b102b45d85476121d89dc84916f3e17526
- kind: local
  path: files/kit
  directory: os-files

build-depends:
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
# wayland-sys is still compiled, and looks for Wayland's .pc file.
- freedesktop-sdk.bst:components/pkg-config.bst
- freedesktop-sdk.bst:components/wayland.bst
# The terminal control's engine: a static library and headers.
- rouge/libghostty-vt.bst

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# Loaded by name at run time by the renderer (dlopen), each with what goes
# without it:
# libwayland-client.so.0: no window.
- freedesktop-sdk.bst:components/wayland.bst
# libxkbcommon.so.0, and the keymaps it reads: the window takes no keys.
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst
# libvulkan.so.1: the window stays on the CPU path (the driver, lavapipe in
# a VM, is the image's Mesa).
- freedesktop-sdk.bst:components/vulkan-icd-loader.bst
# libfontconfig.so.1: no fallback fonts.
- freedesktop-sdk.bst:components/fontconfig.bst
# libicuuc.so (58 to 85, versioned symbols): Japanese, Chinese, Thai, Lao,
# Khmer and Burmese words fall back to one character each (a double-click
# selects one ideograph). Also a dependency of rouge/nodejs.bst.
- freedesktop-sdk.bst:components/icu.bst
# The module no longer loads libEGL or libwayland-egl; libglvnd stays named
# here so that the image does not change under the compositor, which uses
# it.
- freedesktop-sdk.bst:components/libglvnd.bst

variables:
  kitdir: '%{prefix}/lib/rouge/kit'
  licensedir: '%{datadir}/licenses/rouge-kit'
  # Compile jobs; the measurement may set it lower (proposal section 1,
  # the first lever).
  kit-jobs: '${MAXJOBS}'
  # What is compiled, for the build and for the licence step alike.
  kit-features: hunspell,overlay-surfaces,web,terminal-engine

environment:
  MAXJOBS: '%{max-jobs}'
  CARGO_HOME: '%{build-root}/.cargo-home'
  # Kit's release profile has Cargo remove the symbols as it links, and then no
  # copy would hold them. Said here, the last word wins: BuildStream's strip
  # step moves them to the element's debug files, which no image has, so that
  # a crash's offsets can be named (T1888). In RUSTFLAGS and not in the
  # profile, which Cargo hashes into every symbol: the code stays as it was.
  RUSTFLAGS: '%{rust_target_flags} -C strip=none'
  KIT_VT_PREFIX: '%{prefix}'
  KIT_VT_LIBDIR: '%{libdir}'

environment-nocache:
- MAXJOBS

config:
  # The strip step also leaves a packed copy of the function names in the
  # module (.gnu_debugdata, 1.7 MB): taken out, the names are in the debug
  # files alone.
  strip-commands:
  - '%{strip-binaries}'
  - objcopy --remove-section=.gnu_debugdata "%{install-root}%{kitdir}/kit_node_host.node"

  build-commands:
  - |
    cd kit
    # rust-toolchain.toml names the version rustup would fetch; the element
    # builds with freedesktop-sdk's Rust.
    rm -f rust-toolchain.toml
    {
      echo "rustc=$(rustc --version)"; echo "cargo=$(cargo --version)"
      echo "processors=$(nproc)"; echo "jobs=%{kit-jobs}"
      echo "features=--no-default-features --features %{kit-features} (rune-hunspell, T042; menus in a surface of their own, T535; web views, T1662; the terminal's engine, T2811)"
      echo "kit's release profile:"; while IFS= read -r l; do case "$l" in '[profile.release'*) p=1 ;; '') p= ;; esac; [ -n "${p:-}" ] && echo "$l"; done < Cargo.toml
    }
    # What the compile took (T257) is printed in the log and never installed:
    # its seconds and processors differ from one build to the next (T264).
    bash ../os-files/build-measured ../kit-build-memory.txt \
      cargo build --release --frozen --offline -p kit-node-host --no-default-features --features %{kit-features} --jobs "%{kit-jobs}"

  install-commands:
  - install -Dm755 kit/target/release/libkit_node_host.so "%{install-root}%{kitdir}/kit_node_host.node"
  # What the head says of its linking. aarch64 has kernels with 4 and 16 KiB
  # pages among our images, and a segment aligned for less than a kernel's
  # page does not load on it; x86_64's pages are 4 KiB.
  - |
    set -eu
    m=kit/target/release/libkit_node_host.so
    readelf -dW "$m" > dynamic.txt
    readelf -lW "$m" > segments.txt
    bad=0; needed=0; loads=0
    while read -r _ tag rest; do
      case "$tag" in
        '(NEEDED)')
          needed=$((needed + 1)); lib=${rest#*\[}; lib=${lib%\]}
          case "$lib" in
            libc.so.6|libm.so.6|libgcc_s.so.1|ld-linux*) ;;
            *) echo "linking: the module needs $lib"; bad=1 ;;
          esac ;;
        '(TEXTREL)') echo "linking: the module has text relocations"; bad=1 ;;
        '(FLAGS)') case "$rest" in *TEXTREL*) echo "linking: the module has text relocations"; bad=1 ;; esac ;;
      esac
    done < dynamic.txt
    while read -r kind rest; do
      [ "$kind" = LOAD ] || continue
      loads=$((loads + 1)); align=${rest##* }
      [ "%{arch}" != aarch64 ] || [ $((align)) -ge 16384 ] || { echo "linking: a segment is aligned to $align only"; bad=1; }
    done < segments.txt
    [ "$needed" -gt 0 ] && [ "$loads" -gt 0 ] || { echo "linking: readelf said nothing"; bad=1; }
    [ "$bad" -eq 0 ] || exit 1
    while read -r kind rest; do case "$kind $rest" in *NEEDED*|LOAD*) echo "linking: $kind $rest" ;; esac; done < segments.txt
    while read -r a tag rest; do case "$tag" in '(NEEDED)') echo "linking: $tag $rest" ;; esac; done < dynamic.txt
  # The commit of our repository this module was built from (the git_repo
  # source stages it as .git), so that kit/launcher.bst, whose bundles talk
  # to this module, can refuse to build from another one (task T257).
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    [ ${#h} -eq 40 ] || { echo "source-commit: cannot read the commit ($h)"; exit 1; }
    printf '%s\n' "$h" > source-commit
    install -Dm644 source-commit "%{install-root}%{kitdir}/source-commit"
  - install -Dm644 kit/fonts/files/InterVariable.ttf "%{install-root}%{kitdir}/fonts/InterVariable.ttf"
  - install -Dm644 kit/fonts/files/InterVariable-Italic.ttf "%{install-root}%{kitdir}/fonts/InterVariable-Italic.ttf"
  - install -Dm644 kit/fonts/files/CommitMono-VF.ttf "%{install-root}%{kitdir}/fonts/CommitMono-VF.ttf"
  - install -Dm644 kit/fonts/files/RougeSystemThai.ttf "%{install-root}%{kitdir}/fonts/RougeSystemThai.ttf"
  - install -Dm644 kit/fonts/files/RougeSystemKorean.ttf "%{install-root}%{kitdir}/fonts/RougeSystemKorean.ttf"
  # The framework's own licence (D477: MIT OR Apache-2.0), not the root's.
  - install -Dm644 -t "%{install-root}%{licensedir}" kit/LICENSE kit/LICENSE-MIT kit/LICENSE-APACHE
  # Tailwind's colors and sizes are compiled into the module (kit/crates/style-resolve).
  - install -Dm644 kit/crates/style-resolve/assets/LICENSE-tailwindcss "%{install-root}%{licensedir}/tailwindcss/LICENSE"
  - install -Dm644 kit/fonts/files/Inter-LICENSE.txt "%{install-root}%{licensedir}/fonts/Inter-LICENSE.txt"
  - install -Dm644 kit/fonts/files/CommitMono-LICENSE.txt "%{install-root}%{licensedir}/fonts/CommitMono-LICENSE.txt"
  - install -Dm644 kit/fonts/files/RougeSystemThai-LICENSE.txt "%{install-root}%{licensedir}/fonts/RougeSystemThai-LICENSE.txt"
  - install -Dm644 kit/fonts/files/RougeSystemKorean-LICENSE.txt "%{install-root}%{licensedir}/fonts/RougeSystemKorean-LICENSE.txt"
  # The terminal's engine, with uucode's (and its Unicode data's) and Zig's,
  # which are compiled into it (rouge/libghostty-vt.bst).
  - |
    set -eu
    from="%{datadir}/licenses/rouge/libghostty-vt"
    for f in LICENSE uucode/LICENSE.md uucode/LICENSE_unicode uucode/LICENSE_Bjoern_Hoehrmann zig/LICENSE; do
      install -Dm644 "$from/$f" "%{install-root}%{licensedir}/libghostty-vt/$f"
    done
  # Autocorrect's word lists (T343), where kit-autocorrect reads them
  # (crates/autocorrect/src/load.rs: /usr/share/rouge-kit/autocorrect), each
  # checked against the folder's SHA256SUMS. They are not under the
  # licence of our own code: their notice (D221) goes with this element's
  # licences, as data/<set>/NOTICE. The test sample (tests/data) is not
  # installed: it is used only by the crate's own checks.
  - |
    set -eu
    cd kit/crates/autocorrect/data
    sha256sum -c SHA256SUMS
    n=0
    while read -r _ f; do
      install -Dm644 "$f" "%{install-root}%{datadir}/rouge-kit/autocorrect/$f"
      n=$((n + 1))
    done < SHA256SUMS
    [ "$n" -eq 4 ] || { echo "autocorrect: $n lists in SHA256SUMS, 4 expected"; exit 1; }
    install -Dm644 NOTICE "%{install-root}%{licensedir}/data/autocorrect/NOTICE"
  # Licences. Vendoring follows the lock file, which also holds crates this
  # build does not compile, so the check is on the crates COMPILED: cargo
  # tree for this build's package, features and platform. Each one's licence
  # files are installed with an index; the build fails on a vendored folder
  # count that differs from the lock file, on a compiled crate with neither a
  # licence file nor a licence field, and on a compiled crate whose licence
  # is MPL or GPL-family with no permissive alternative (none is, since the
  # renderer's update replaced spellbook, the one MPL-2.0 crate D211 had
  # let ship). The build sandbox has no sed or grep: plain shell.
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
    done < kit/Cargo.lock
    have=$(( $(ls "$v" | wc -l) ))
    [ "$have" -eq "$want" ] || { echo "licences: $have vendored folders, $want packages in the lock file"; exit 1; }
    # To a file first: in a pipe, a failed cargo tree would leave an empty
    # list and a check that passes.
    (cd kit && cargo tree --frozen --offline -p kit-node-host --no-default-features --features %{kit-features} -e normal,build \
       --prefix none --format '{p}|{l}') > compiled.raw
    sort -u compiled.raw > compiled.txt
    mkdir -p "$out"
    printf 'crate\tlicence field\tfiles\n' > "$out/INDEX"
    n=0; ours=0
    while IFS='|' read -r p lic; do
      lic=${lic% (\*)}
      set -- $p
      c="$1-${2#v}"
      [ ! -e "$out/$c" ] || continue
      case "$lic" in
        *MPL*|*GPL*|*EUPL*|*EPL-*|*CDDL*|*OSL-*)
          case "$lic" in
            *MIT*|*Apache-2.0*) ;;
            *) echo "licences: $c is compiled in and its licence is $lic, with no permissive alternative"; exit 1 ;;
          esac ;;
      esac
      d="$v/$c"
      if [ ! -d "$d" ]; then
        # Our own workspace crates (path packages): kit/'s LICENSE files.
        case "$p" in *"(/"*) ours=$((ours + 1)); mkdir -p "$out/$c"; continue ;; esac
        echo "licences: $c is compiled but not vendored"; exit 1
      fi
      files=""
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            files="$files ${f##*/}" ;;
        esac
      done
      [ -n "$lic$files" ] || { echo "licences: $c has neither a licence file nor a licence field"; exit 1; }
      mkdir -p "$out/$c"
      for f in $files; do cp -R "$d/$f" "$out/$c/"; done
      printf '%s\t%s\t%s\n' "$c" "${lic:-(none)}" "${files# }" >> "$out/INDEX"
      n=$((n + 1))
    done < compiled.txt
    [ "$n" -gt 0 ] || { echo "licences: no compiled crate was listed"; exit 1; }
    echo "licences: $have vendored crates ($want in the lock file); $n compiled crates with their licence files, $ours of our own"
    # What is inside the module and brings no license text (T1738): by os/files/license-texts, read
    # from the same commit as the lock file. It stops the build when a text is missing.
    bash os/files/license-texts/collect . compiled.raw kit/Cargo.lock "$v" "%{install-root}%{licensedir}"
