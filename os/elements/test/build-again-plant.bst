# In no image. What the reproducibility check must catch: an element that
# comes out different each time it is built, from the same inputs and so
# under the same key (os/tools/build-again prove, task T264). Each run of
# the check builds it twice and must find and name every difference: a
# file's contents, a link's target, a file's name, whether it is
# executable, inside an archive an entry's date, mode, owner and contents,
# and in an image the layer. What is named fixed never changes and must not
# be named, nor the image's first layer.
# License texts: none. It enters no image.
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/tar.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - |
    chance() { cat /proc/sys/kernel/random/uuid; }
    work="$PWD"
    cd "%{install-root}"
    echo "the same each time" > fixed
    chance > contents
    ln -s "$(chance)" link
    touch "name-$(chance)"
    # Sixteen files, each executable or not by chance: that two builds give
    # all sixteen alike happens once in 65,536.
    mkdir modes
    for i in 0 1 2 3 4 5 6 7 8 9 a b c d e f; do
      echo "$i" > "modes/$i"
      case "$(chance)" in [0-7]*) chmod 755 "modes/$i" ;; *) chmod 644 "modes/$i" ;; esac
    done
    # An archive, as an image's layer is: here a file has a date, a mode
    # and an owner, which the artifact itself does not keep.
    mkdir "$work/entries" && cd "$work/entries"
    echo "the same each time" | tee fixed date > owner
    chance > contents
    touch -d @1000000000 fixed contents owner
    touch -d "@$(date +%s)" date
    pack() { tar --sort=name --numeric-owner "$@"; }
    pack --owner=0 --group=0 -cf "$work/one" fixed
    pack --owner=0 --group=0 -cf "$work/two" fixed date contents
    pack --owner="$((0x$(chance | cut -c1-5)))" --group=0 --mode="$(printf '%o' "$((0x$(chance | cut -c1-3)))")" -rf "$work/two" owner
    cp "$work/two" "%{install-root}/archive.tar"
    # The two as the layers of an image: its parts are named after their
    # contents, so the second layer, the manifest and the configuration have
    # other names each time.
    mkdir -p "%{install-root}/image/blobs/sha256" && cd "%{install-root}/image"
    part() {
      local sum
      sum="$(sha256sum < "$1" | cut -d' ' -f1)"
      cp "$1" "blobs/sha256/$sum"
      printf '{"digest": "sha256:%s", "size": %s}' "$sum" "$(stat -c %s "$1")"
    }
    one="$(part "$work/one")" && two="$(part "$work/two")"
    printf '{"rootfs": {"diff_ids": ["%s", "%s"]}}' "$(sha256sum < "$work/one")" "$(sha256sum < "$work/two")" > "$work/config"
    printf '{"config": %s, "layers": [%s, %s]}' "$(part "$work/config")" "$one" "$two" > "$work/manifest"
    printf '{"manifests": [%s]}' "$(part "$work/manifest")" > index.json
    printf '{"imageLayoutVersion": "1.0.0"}' > oci-layout
