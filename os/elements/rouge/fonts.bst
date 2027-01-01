# The image's font preferences (task T373; os/docs/fonts.md): which family
# fontconfig gives for each generic name (sans-serif, serif, monospace,
# system-ui, emoji), for each script, and for each Han variant by the
# text's language. The file was written by the desktop side (T251). The
# fonts are freedesktop-sdk's; a preference for a family an image lacks is
# passed over, so the file is in every image.
#
# The file lives under /usr, verified with the rest of /usr, in the folder
# fontconfig itself names for it by default (freedesktop-sdk moved its own
# to /etc/fonts/conf.avail); a link in /etc/fonts/conf.d, the folder
# fontconfig reads, points at it. /etc is made again from the image at
# every start (spec 21 section 2.6), so an update brings the link with it.
# Its number, 52, comes after 50-user.conf and 51-local.conf: a person's
# own preferences and the machine's local.conf come before ours.
#
# The build checks that fontconfig reads the file without a word.
#
# With it, the license text of Caladea (T2942), a font of freedesktop-sdk's
# platform whose release brings none; the font files name the Apache License
# 2.0. Our own files here are GPL-3.0-only: that text is in the image with
# rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/fonts
- kind: local
  path: files/license-texts/texts
  directory: license-texts

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/fontconfig.bst

variables:
  strip-binaries: ''
  licensedir: '%{datadir}/licenses/rouge-fonts'

config:
  build-commands:
  - |
    # A configuration of the file alone, no fonts: fontconfig writes any
    # fault of the file (a parse error, an unknown element or value) on
    # stderr.
    printf '%s\n' '<?xml version="1.0"?>' '<fontconfig>' \
      "<include>$PWD/52-rouge-fonts.conf</include>" "<cachedir>$PWD/cache</cachedir>" \
      '</fontconfig>' > check.conf
    HOME="$PWD" FONTCONFIG_FILE="$PWD/check.conf" fc-conflist > conflist.txt 2> err.txt
    HOME="$PWD" FONTCONFIG_FILE="$PWD/check.conf" fc-match sans-serif >> conflist.txt 2>> err.txt || true
    cat conflist.txt err.txt
    # Listed as read (the sandbox has no grep).
    listed=no
    while IFS= read -r line; do
      case "$line" in "+ $PWD/52-rouge-fonts.conf:"*) listed=yes ;; esac
    done < conflist.txt
    test "$listed" = yes
    test ! -s err.txt

  install-commands:
  - install -Dm644 52-rouge-fonts.conf "%{install-root}%{datadir}/fontconfig/conf.avail/52-rouge-fonts.conf"
  - install -d "%{install-root}%{sysconfdir}/fonts/conf.d"
  - ln -sr "%{install-root}%{datadir}/fontconfig/conf.avail/52-rouge-fonts.conf" "%{install-root}%{sysconfdir}/fonts/conf.d/52-rouge-fonts.conf"
  - |
    install -d "%{install-root}%{licensedir}"
    { printf '%s\n\n' 'Caladea, Copyright (c) 2012 Huerta Tipografia'; cat license-texts/Apache-2.0; } > "%{install-root}%{licensedir}/Caladea-LICENSE.txt"
    chmod 644 "%{install-root}%{licensedir}/Caladea-LICENSE.txt"
