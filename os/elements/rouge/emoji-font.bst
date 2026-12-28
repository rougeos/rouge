# The system's emoji: Noto 3D, Google's published font, changed by our script
# so that emoji are as large as the Mac's and every program places them right
# (task T131; os/docs/fonts.md, "Emoji").
#
# It keeps the family's name, Noto Color Emoji, which programs ask for, and
# takes the place of freedesktop-sdk's flat font of that name, file for file:
# freedesktop-sdk's platform brings that one into every image, and two files of
# one name would leave the choice to each program. So this element depends on
# it, to be staged after it, and may write over that one file.
#
# The published file is 148 MB, ours 58 MB. The script uses Python's standard
# library alone and gives the same bytes each time: they are checked here, so a
# Python that gave others would stop the build.
#
# It goes into an image together with the framework's switch for the size of
# emoji in text (set_emoji_by_text_size): without it, emoji are too small in
# text under 24 points in our own apps.
#
# Under the SIL Open Font License 1.1, as a modified version; its text is
# installed. TEST/dev image only for now (oci/test/stack.bst), with the desktop.
kind: manual

sources:
- kind: remote
  url: github:googlefonts/noto-emoji/raw/v2026-09-24-unicode18_0/3D/fonts/Noto-3D-128.ttf
  ref: 6f4312a7c02d0c9de88095ee65e320ffe9316d2d8d56e4c515e7181fca5ed439
- kind: remote
  url: github:googlefonts/noto-emoji/raw/v2026-09-24-unicode18_0/3D/fonts/LICENSE
  filename: OFL.txt
  ref: 6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2
- kind: local
  path: files/emoji-font

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/python3.bst

depends:
- freedesktop-sdk.bst:components/noto-emoji.bst

variables:
  strip-binaries: ''
  font: '%{datadir}/fonts/noto-emoji/NotoColorEmoji.ttf'
  licensedir: '%{datadir}/licenses/rouge-emoji-font'

config:
  build-commands:
  - |
    set -eu
    python3 -I emoji-font.py Noto-3D-128.ttf made.ttf
    echo 'f95b374e4f102348c55db59fa97159e8dfa709c03a31c2a7c3829e97e87cdd08  made.ttf' | sha256sum -c -

  install-commands:
  - |
    set -eu
    install -Dm644 made.ttf "%{install-root}%{font}"
    install -Dm644 -t "%{install-root}%{licensedir}" OFL.txt NOTICE.txt

public:
  bst:
    overlap-whitelist:
    - '%{font}'
