# In no image. What the reproducibility check must catch: an element that
# comes out different each time it is built, from the same inputs and so
# under the same key (os/tools/build-again, task T264). The check builds it
# twice and must fail, with every changing file named: by its contents, by
# a link's target, by its name, by whether it is executable, and inside an
# archive by date, mode and contents. /fixed never changes and must not be
# named.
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
    echo "the same each time" > fixed
    echo "the same each time" > date
    chance > contents
    touch -d @1000000000 fixed contents
    touch -d "@$(date +%s)" date
    tar --sort=name --owner=0 --group=0 --numeric-owner -cf "%{install-root}/archive.tar" fixed date contents
