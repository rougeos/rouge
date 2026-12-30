# The app framework as one Flatpak extension, which every app of ours that is
# installed as a Flatpak declares (task T245; decisions D402 and D406;
# os/docs/app-delivery.md). In no image: nothing under oci/ depends on it.
#
#   runtime/com.rougeos.Platform.Kit/ARCH/COMMIT-PLATFORM
#
# COMMIT is the first 12 digits of the commit the framework was built from
# (the native module's source-commit): until the framework's interface has a
# number of its own, each framework release is its own branch, and an app
# runs on the one it was built with. PLATFORM is the stock Freedesktop
# Platform's branch. Both are read here. The framework's own source is here
# for one word of the metadata, the steps of its interface that it serves
# (T1183): its ref is moved with kit/node-host.bst's, and compared with it.
#
# The files are the image's own, copied unchanged from the same artifacts and
# compared after the copy (strip is off):
#
#   /files/bin/node                    rouge/nodejs.bst
#   /files/bin/kit-run                 os/files/delivery/kit-run: starts an app
#   /files/lib/libcares.so.2           freedesktop-sdk's c-ares: Node links it and the
#                                      stock Platform does not have it (measured, T245)
#   /files/kit/                        kit/node-host.bst's module, fonts and source-commit,
#                                      kit/launcher.bst's kit-react.mjs
#   /files/share/autocorrect/          kit/node-host.bst's word lists
#   /files/libexec/rouge/picture-helper    rouge/picture-helper.bst's program and the
#   /files/libexec/rouge/picture-decoders/ decoders it starts: how an app gets the pixels
#                                      of a picture (T1017, os/docs/picture-helper.md).
#                                      The framework starts it at this path, below where
#                                      the app mounts the extension
#   /files/libexec/rouge/poppler/      delivery/poppler.bst: pdfinfo, pdftoppm and
#                                      libpoppler, which `page` starts for a PDF
#                                      (T2647). GPL, with its own NOTICE and license
#                                      texts, and linked by nothing else here
#   /files/lib/kit/.ref                empty: with it an update leaves an open app
#                                      its old files (os/docs/web-engine-delivery.md)
#   /files/share/licenses/             the licences of all of it (Node's file holds c-ares's too)
#   /metadata, /branch, /ref           the extension's metadata, its branch, its full name.
#                                      Its group [Rouge Framework] says which steps of the
#                                      interface it serves, as an app's says which it needs
#                                      (kit/docs/interface-number.md, "Before the download")
#   /framework.json                    what an app's packaging needs to name it: extension,
#                                      branch, platform, directory, libraries, start,
#                                      app_branch, and for an app with a web view
#                                      web_engine, web_engine_branch,
#                                      web_engine_directory (web-engine.bst). The names
#                                      are written there once
#
# Left out: kit-system (kit/system.bst), the helper for system values. It
# reads the system bus and runs two of the image's own programs, and a
# sandboxed app has neither.
kind: manual

sources:
- kind: git_repo
  url: github:rougeos/rouge.git
  track: main
  ref: 1aee2b5fa93569a1ecb6880217a022008e813290
- kind: local
  path: files/delivery
  directory: os-delivery

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/c-ares.bst
- rouge/nodejs.bst
- kit/node-host.bst
- kit/launcher.bst
- rouge/picture-helper.bst
- filename: delivery/poppler.bst
  config:
    location: /delivery/poppler

(@):
- include/delivery.yml

variables:
  # The files stay the image's own.
  strip-binaries: ''
  kitdir: '%{prefix}/lib/rouge/kit'
  helperdir: '%{libexecdir}/rouge'
  out: '%{install-root}/files'

config:
  build-commands:
  - |
    h=$(cat .git/HEAD)
    case "$h" in "ref: "*) h=$(cat ".git/${h#ref: }") ;; esac
    m=$(cat "%{kitdir}/source-commit")
    if [ "$h" != "$m" ]; then
      echo "delivery/framework.bst is at commit $h, kit/node-host.bst at $m: move the refs to the same commit"
      exit 1
    fi
  # Every library Node, the module and the picture helper's programs link is
  # in the stock Platform (platform-libraries, by name), brought by one that
  # is, or carried here. A new one stops the build: an app would not start.
  # And none of them links libpoppler, which is GPL.
  - |
    set -eu
    for ld in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$ld" ] && break; done
    known=" libcares.so.2 "
    while read -r n _; do case "$n" in ''|'#'*) ;; *) known="$known$n " ;; esac; done < os-delivery/platform-libraries
    bad=0
    for b in %{bindir}/node %{kitdir}/kit_node_host.node %{helperdir}/picture-helper %{helperdir}/picture-decoders/*; do
      "$ld" --list "$b" > linked
      # What the Platform's own libraries link is in the Platform with them.
      brought=" "
      while read -r n _ at _; do
        case "$known" in *" $n "*) brought="$brought$("$ld" --list "$at" | while read -r m _; do printf '%s ' "${m##*/}"; done)" ;; esac
      done < linked
      while read -r n _; do
        n=${n##*/}
        # The file itself, the kernel's page and the loader.
        case "$n" in
        '('*|linux-vdso.so.*|ld-linux*) continue ;;
        libpoppler*) echo "$b links $n: Poppler is GPL, and only pdfinfo and pdftoppm load it"; bad=1; continue ;;
        esac
        case "$known$brought" in *" $n "*) ;; *) echo "$b links $n, which is not in platform-libraries"; bad=1 ;; esac
      done < linked
    done
    exit $bad

  install-commands:
  - |
    set -eu
    same() { [ "$(sha256sum < "$1")" = "$(sha256sum < "$2")" ] || { echo "$2 is not $1"; exit 1; }; }
    copy() { install -Dm"$1" "$2" "%{out}/$3"; same "$2" "%{out}/$3"; }
    copy 755 %{bindir}/node bin/node
    copy 755 %{libdir}/libcares.so.2 lib/libcares.so.2
    copy 755 %{kitdir}/kit_node_host.node kit/kit_node_host.node
    copy 644 %{kitdir}/kit-react.mjs kit/kit-react.mjs
    copy 644 %{kitdir}/source-commit kit/source-commit
    # An empty file at the extension's own mount folder, below its files:
    # Flatpak locks the deployed checkout only when it is there. Without it an
    # update empties the folder under an app that is open (T1662, DL8).
    install -Dm644 /dev/null "%{out}/lib/kit/.ref"
    n=0
    for f in %{kitdir}/fonts/*; do copy 644 "$f" "kit/fonts/${f##*/}"; n=$((n + 1)); done
    [ "$n" -eq 5 ] || { echo "$n fonts, 5 expected (kit-run names them)"; exit 1; }
    for f in %{datadir}/rouge-kit/autocorrect/*; do copy 644 "$f" "share/autocorrect/${f##*/}"; done
    copy 755 os-delivery/kit-run bin/kit-run
    copy 755 %{helperdir}/picture-helper libexec/rouge/picture-helper
    for f in jpeg library loader page processors.so; do copy 755 "%{helperdir}/picture-decoders/$f" "libexec/rouge/picture-decoders/$f"; done
    # Poppler, whole and as it is. A decoder that is new there is taken or left out by name, never missed.
    cp -R /delivery/poppler/poppler "%{out}/libexec/rouge/poppler"
    [ "$(ls %{helperdir}/picture-decoders | tr '\n' ' ')" = "jpeg library loader page processors.so " ] || { ls %{helperdir}/picture-decoders; exit 1; }
    echo "the picture helper, its decoders and Poppler: $(du -sb "%{out}/libexec/rouge" | cut -f1) bytes"
    install -d "%{out}/share/licenses"
    cp -R %{datadir}/licenses/rouge-kit "%{out}/share/licenses/rouge-kit"
    cp -R %{datadir}/licenses/rouge-picture-helper "%{out}/share/licenses/rouge-picture-helper"
    copy 644 %{datadir}/licenses/rouge/nodejs/LICENSE share/licenses/nodejs/LICENSE
    # No link under files/: what it points at would not be in the stock Platform.
    shopt -s globstar dotglob
    for f in "%{out}"/**; do [ ! -L "$f" ] || { echo "a link: $f"; exit 1; }; done
    shopt -u globstar dotglob
  - |
    set -eu
    # kit-run looks for the web engine beside where the framework is mounted.
    run=$(cat os-delivery/kit-run)
    [[ $run == *'/web-engine/kit-web-engine'* && %{web-engine-directory} = lib/web-engine ]] ||
      { echo "kit-run and include/delivery.yml do not name the same folder for the web engine"; exit 1; }
    line=$(cat kit/crates/web/src/line.rs)
    [[ $line =~ pub\ const\ NUMBER:\ u32\ =\ ([0-9]+)\; ]] || { echo "no NUMBER in kit/crates/web/src/line.rs"; exit 1; }
    web_branch=${BASH_REMATCH[1]}-%{platform-branch}
    commit=$(cat %{kitdir}/source-commit)
    [ ${#commit} -eq 40 ] || { echo "source-commit is '$commit'"; exit 1; }
    branch=${commit:0:12}-%{platform-branch}
    serves=$(node kit/packages/cli/interface/serves.mjs)
    # Both ends of one number. (No grep in this sandbox.)
    [[ $serves =~ ^([0-9]+)\.[0-9]+-([0-9]+)\.[0-9]+$ && ${BASH_REMATCH[1]} = "${BASH_REMATCH[2]}" ]] || { echo "serves is '$serves'"; exit 1; }
    printf '[Runtime]\nname=%{framework-id}\n\n[Rouge Framework]\nserves=%s\n' "$serves" | tee "%{install-root}/metadata"
    # directory: where the app mounts the extension, below /app. libraries and
    # start: below that directory.
    printf '{\n  "extension": "%s",\n  "branch": "%s",\n  "platform": "%s",\n  "directory": "%s",\n  "libraries": "%s",\n  "start": "%s",\n  "app_branch": "%s",\n  "web_engine": "%s",\n  "web_engine_branch": "%s",\n  "web_engine_directory": "%s"\n}\n' \
      "%{framework-id}" "$branch" "%{platform-branch}" lib/kit lib bin/kit-run stable "%{web-engine-id}" "$web_branch" "%{web-engine-directory}" | tee "%{install-root}/framework.json"
    echo "$branch" > "%{install-root}/branch"
    echo "runtime/%{framework-id}/%{arch}/$branch" | tee "%{install-root}/ref"
