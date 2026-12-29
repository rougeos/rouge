# Poppler's `pdfinfo`, `pdftoppm` and `libpoppler`, as the framework's extension
# carries them (task T2647): the picture helper's `page` starts the two to read a
# PDF, and the stock Freedesktop Platform has none of them. In no image by
# itself; delivery/framework.bst copies the folder to
# /files/libexec/rouge/poppler/.
#
#   /poppler/bin/pdfinfo, pdftoppm    freedesktop-sdk's, unchanged
#   /poppler/lib/libpoppler.so.N      under the name the two ask for
#   /poppler/licenses/                Poppler's license texts, as regular files
#   /poppler/NOTICE                   version, license, source address
#
# Poppler is GPL-2.0 or GPL-3.0, the framework is not. So it is a folder of its
# own: the two are programs that our code starts and reads the output of, and
# nothing of ours links libpoppler (framework.bst checks that).
kind: manual

sources:
- kind: local
  path: files/delivery
  directory: os-delivery

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/poppler.bst

variables:
  # The files stay freedesktop-sdk's own.
  strip-binaries: ''
  out: '%{install-root}/poppler'

config:
  install-commands:
  - |
    set -eu
    for ld in /lib64/ld-linux-x86-64.so.2 /lib/ld-linux-aarch64.so.1; do [ -e "$ld" ] && break; done
    install -Dm755 -t "%{out}/bin" %{bindir}/pdfinfo %{bindir}/pdftoppm
    # libpoppler where the loader finds it, under the name the two ask for.
    for b in pdfinfo pdftoppm; do
      "$ld" --list %{bindir}/$b > linked
      found=0
      while read -r n _ at _; do
        case "$n" in libpoppler.so.*) install -Dm755 "$at" "%{out}/lib/$n"; found=1 ;; esac
      done < linked
      [ "$found" = 1 ] || { echo "$b links no libpoppler"; exit 1; }
    done
    set -- "%{out}"/lib/*
    [ $# -eq 1 ] || { echo "not one libpoppler: $*"; exit 1; }

    # Every library of the three is in the stock Platform (poppler-libraries,
    # by name), brought by one that is, or is libpoppler itself.
    known=" "
    for list in os-delivery/platform-libraries os-delivery/poppler-libraries; do
      while read -r n _; do
        case "$n" in ''|'#'*) ;; libpoppler*) echo "$n must not be listed"; exit 1 ;; *) known="$known$n " ;; esac
      done < "$list"
    done
    bad=0
    for b in "%{out}"/bin/* "%{out}"/lib/*; do
      LD_LIBRARY_PATH="%{out}/lib" "$ld" --list "$b" > linked
      brought=" "
      while read -r n _ at _; do
        case "$known" in *" $n "*) brought="$brought$("$ld" --list "$at" | while read -r m _; do printf '%s ' "${m##*/}"; done)" ;; esac
      done < linked
      while read -r n _ at _; do
        n=${n##*/}
        case "$n" in
        '('*|linux-vdso.so.*|ld-linux*) continue ;;
        libpoppler.so.*) [ "$at" = "%{out}/lib/$n" ] || { echo "$b finds $n at $at"; bad=1; }; continue ;;
        esac
        case "$known$brought" in *" $n "*) ;; *) echo "$b links $n, which the stock Platform is not known to have"; bad=1 ;; esac
      done < linked
    done
    [ $bad = 0 ]

    # Regular files: freedesktop-sdk's texts may be links to shared ones, which
    # the stock Platform does not have.
    install -d "%{out}/licenses"
    cp -LR %{datadir}/licenses/freedesktop-sdk/poppler/. "%{out}/licenses/"
    for t in COPYING COPYING3; do [ -s "%{out}/licenses/$t" ] || { echo "no license text $t"; exit 1; }; done
    said=$(LD_LIBRARY_PATH="%{out}/lib" "%{out}/bin/pdfinfo" -v 2>&1) || true
    [[ $said =~ pdfinfo\ version\ ([0-9]+\.[0-9]+\.[0-9]+) ]] || { echo "pdfinfo says '$said'"; exit 1; }
    version=${BASH_REMATCH[1]}
    printf '%s\n' \
      "Poppler $version: the programs bin/pdfinfo and bin/pdftoppm and the library in lib/." \
      "License: GPL-2.0 or GPL-3.0, in licenses/." \
      "Source: https://poppler.freedesktop.org/poppler-$version.tar.xz" \
      "Built unchanged by freedesktop-sdk (components/poppler.bst): https://gitlab.com/freedesktop-sdk/freedesktop-sdk" \
      "" \
      "These are programs of their own, which the framework's picture helper starts." \
      "Nothing else in this extension links them or their library." > "%{out}/NOTICE"

    shopt -s globstar dotglob
    for f in "%{out}"/**; do [ ! -L "$f" ] || { echo "a link: $f"; exit 1; }; done
    echo "Poppler: $(du -sb "%{out}" | cut -f1) bytes"
