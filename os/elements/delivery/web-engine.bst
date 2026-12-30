# The web engine as a Flatpak extension of its own, which an app with a web
# view names beside the framework's (T1662; os/docs/web-engine-delivery.md).
# It is in the TEST/dev image's own app installation, for Cosmos
# (delivery/core.bst), and in no product image. Its files are the ready-made
# ones of cef-ready-made.bst, so A PRODUCT MAY NOT TAKE IT while they are.
#
#   runtime/com.rougeos.Platform.Web/ARCH/NUMBER-PLATFORM
#
# NUMBER is the number of the interface between the framework and the engine
# (kit/crates/web/src/line.rs), so that a repair replaces the engine in place
# and no app is built again. PLATFORM is the stock Freedesktop Platform's
# branch, which the program and its libraries are built against.
#
#   /files/kit-web-engine     the launcher (files/web-engine/kit-web-engine),
#                             which starts the engine of one build folder
#                             through the helper that shuts pages in
#   /files/BUILD/kit-web-engine   the engine's program, kit's crate web-cef
#   /files/BUILD/libcef.so, ...   Chromium: what the program looks for beside itself
#   /files/BUILD/zypak/       the helper (delivery/zypak.bst)
#   /files/lib/web-engine/.ref  empty: Flatpak locks the deployed checkout only
#                             when it is there, so that an update leaves an
#                             open app its old files (test DL8)
#   /files/share/licenses/    CEF's licence, Chromium's credits, ours and the
#                             crates'
#   /metadata, /branch, /ref  as the framework's extension
#   /checks/walls             the framework's check that pages are shut in
#                             (kit/crates/web/tests/walls.rs), for the TEST
#                             repository; no part of the extension
#
# BUILD is the hash of everything in that folder (names, whether executable, and
# bytes), so a newer extension that differs in any file has its files elsewhere:
# those of an open app are never mixed with them. The same inputs give the same
# name.
#
# Pages are shut in by the engine's own protection through the helper
# (os/docs/web-engine-delivery.md). Without the helper the engine shows no page
# in a package and says why.
# Another commit of ours: the framework's half of shutting pages in (T2732),
# until it is on main, for trials only.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: e145773f875c8af4a0ef8c96068a3b687f6af4f0
- kind: cargo-vendor
  manifest: kit/Cargo.toml
  ref: 47c313ec84d3b0c4a75c3214571f33b123fa8f269ee92de403527e6857cf14fc
- kind: local
  path: files/web-engine
  directory: os-web
- kind: local
  path: files/license-texts/collect
  directory: license-texts
- kind: local
  path: files/license-texts/texts
  directory: license-texts/texts
- kind: local
  path: files/license-texts/index.d/web-engine
  directory: license-texts

build-depends:
# Every library of the stock Platform, against which the engine is linked.
- freedesktop-sdk.bst:platform.bst
- freedesktop-sdk.bst:public-stacks/buildsystem-rust.bst
- freedesktop-sdk.bst:components/binutils.bst
- freedesktop-sdk.bst:components/cmake.bst
- freedesktop-sdk.bst:components/ninja.bst
- freedesktop-sdk.bst:components/pkg-config.bst
- filename: delivery/cef-ready-made.bst
  config:
    location: /cef
- filename: delivery/zypak.bst
  config:
    location: /zypak

(@):
- include/delivery.yml

variables:
  # The engine's files come stripped, and cargo's release profile strips the
  # program.
  strip-binaries: ''
  cefdir: '/cef%{libdir}/rouge-cef'
  out: '%{install-root}/files'

environment:
  MAXJOBS: '%{max-jobs}'
  CARGO_HOME: '%{build-root}/.cargo-home'

environment-nocache:
- MAXJOBS

config:
  build-commands:
  # The same engine as the framework's own checks use.
  - |
    set -eu
    if [ -f "%{cefdir}/ready-made" ]; then
      pins=$(cat kit/crates/web-cef/fetch.sh)
      v=$(cat "%{cefdir}/version"); s=$(cat "%{cefdir}/sha1")
      [[ $pins == *"VERSION=\"$v\""* && $pins == *"SHA1=$s "* ]] ||
        { echo "cef-ready-made.bst has $v ($s), which kit/crates/web-cef/fetch.sh does not pin"; exit 1; }
    fi
  - |
    set -eu
    cd kit
    rm -f rust-toolchain.toml
    CEF_PATH="%{cefdir}" cargo build --release --frozen --offline -p kit-web-cef --bin kit-web-engine --jobs "$MAXJOBS"
    cargo test --release --frozen --offline -p kit-web --test walls --no-run --jobs "$MAXJOBS" > walls.log 2>&1 ||
      { cat walls.log; exit 1; }

  install-commands:
  - |
    set -eu
    folder="%{out}/build"
    install -Dm755 kit/target/release/kit-web-engine "$folder/kit-web-engine"
    for f in libcef.so libvk_swiftshader.so libvulkan.so.1 vk_swiftshader_icd.json v8_context_snapshot.bin \
        chrome_100_percent.pak chrome_200_percent.pak resources.pak icudtl.dat; do
      install -m644 "%{cefdir}/$f" "$folder/$f"
    done
    cp -R "%{cefdir}/locales" "$folder/locales"
    cp -R "/zypak%{libdir}/rouge-zypak" "$folder/zypak"
    install -Dm644 /dev/null "%{out}/%{web-engine-directory}/.ref"

  - |
    set -eu
    exe=$(sed -n 's/^ *Executable tests\/walls\.rs (\(.*\))$/\1/p' kit/walls.log)
    install -Dm755 "kit/$exe" "%{install-root}/checks/walls"

  # Every library the engine links is in the stock Platform (os-web/libraries,
  # by name) or here. A new one stops the build: the engine would not start.
  - |
    set -eu
    known=" "
    while read -r n _; do case "$n" in ''|'#'*) ;; *) known="$known$n " ;; esac; done < os-web/libraries
    bad=0
    folder="%{out}/build"
    for b in "$folder"/kit-web-engine "$folder"/*.so "$folder"/*.so.* "$folder"/zypak/*; do
      readelf -d "$b" > dynamic
      while read -r _ tag _ _ name; do
        [ "$tag" = "(NEEDED)" ] || continue
        name=${name#[}; name=${name%]}
        [ -e "$folder/$name" ] && continue
        case "$known" in *" $name "*) ;; *) echo "${b##*/} links $name, which is not in os/files/web-engine/libraries"; bad=1 ;; esac
      done < dynamic
    done
    exit $bad

  # The folder takes the name of its own contents, and the launcher names it.
  - |
    set -eu
    export LC_ALL=C
    shopt -s globstar dotglob nullglob
    cd "%{out}/build"
    for f in **; do
      [ -f "$f" ] || continue
      mode=644; [ ! -x "$f" ] || mode=755
      sum=$(sha256sum < "$f")
      printf '%s %s %s\n' "$mode" "${sum%% *}" "$f"
    done > "%{build-root}/engine-files"
    id=$(sha256sum < "%{build-root}/engine-files")
    id=${id:0:32}
    cd "%{out}"
    mv build "$id"
    launcher=$(cat "%{build-root}/os-web/kit-web-engine")
    printf '%s\n' "${launcher//@BUILD@/$id}" > kit-web-engine
    chmod 755 kit-web-engine
    echo "the engine's folder: $id"

  # Licences: CEF's and Chromium's, ours, and those of each crate compiled
  # into the program.
  - |
    set -eu
    out="%{out}/share/licenses"
    install -d "$out"
    cp -R "/cef%{datadir}/licenses/rouge-cef" "$out/cef"
    cp -R "/zypak%{datadir}/licenses/rouge-zypak" "$out/zypak"
    install -Dm644 -t "$out/rouge-kit" kit/LICENSE kit/LICENSE-MIT kit/LICENSE-APACHE
    v=.cargo-home/vendor
    (cd kit && cargo tree --frozen --offline -p kit-web-cef -e normal,build --prefix none --format '{p}|{l}') > compiled.raw
    sort -u compiled.raw > compiled.txt
    n=0
    while IFS='|' read -r p lic; do
      lic=${lic% (\*)}
      set -- $p
      c="$1-${2#v}"
      d="$v/$c"
      if [ ! -d "$d" ]; then
        # Our own crates: kit/'s LICENSE files.
        case "$p" in *"(/"*) continue ;; esac
        echo "licences: $c is compiled but not vendored"; exit 1
      fi
      case "$lic" in
        *MPL*|*GPL*|*EUPL*|*EPL-*|*CDDL*|*OSL-*)
          case "$lic" in *MIT*|*Apache-2.0*) ;; *) echo "licences: $c is $lic, with no permissive alternative"; exit 1 ;; esac ;;
      esac
      mkdir -p "$out/crates/$c"
      for f in "$d"/*; do
        case "${f##*/}" in
          [Ll][Ii][Cc][Ee][Nn][CcSs][Ee]* | [Cc][Oo][Pp][Yy][Ii][Nn][Gg]* | [Nn][Oo][Tt][Ii][Cc][Ee]* | [Uu][Nn][Ll][Ii][Cc][Ee][Nn][Ss][Ee]*)
            cp -R "$f" "$out/crates/$c/" ;;
        esac
      done
      n=$((n + 1))
    done < compiled.txt
    [ "$n" -gt 0 ] || { echo "licences: no compiled crate was listed"; exit 1; }
    bash license-texts/collect . compiled.raw kit/Cargo.lock "$v" "$out"
  - |
    set -eu
    line=$(cat kit/crates/web/src/line.rs)
    [[ $line =~ pub\ const\ NUMBER:\ u32\ =\ ([0-9]+)\; ]] || { echo "no NUMBER in kit/crates/web/src/line.rs"; exit 1; }
    number=${BASH_REMATCH[1]}
    branch=$number-%{platform-branch}
    mark=false; [ ! -f "%{cefdir}/ready-made" ] || mark=true
    printf '[Runtime]\nname=%{web-engine-id}\n\n[Rouge Web Engine]\ninterface=%s\nversion=%s\nready-made=%s\n' \
      "$number" "$(cat "%{cefdir}/version")" "$mark" | tee "%{install-root}/metadata"
    echo "$branch" > "%{install-root}/branch"
    echo "runtime/%{web-engine-id}/%{arch}/$branch" | tee "%{install-root}/ref"
    du -sb "%{out}" "%{out}"/*/libcef.so "%{out}"/*/locales "%{out}"/*/zypak
