# The Chinese word list and language model of fcitx5's pinyin, as the project
# that makes it ships them (task T2308; the owner's choice of 2026-12-28, task
# T1922). An element of its own, so that another list can take its place: it
# turns two pinned downloads into the three files with libime's own tools, as
# libime's build does. Where they come from and what is known of their licence
# is in the notice installed beside them (files/typing/pinyin-words-NOTICE.txt).
#
# The model is taken as shipped. Cut versions of it, made from the same file,
# were measured (packed by zstd -10; of 40 sentences, first offer right):
#   as shipped 28.3 MB 37; no 3-word rows 17.6 MB 36; rows that add little
#   cut 23.5 MB 37 or 18.7 MB 35; both cuts 14.3 MB 33.
kind: manual

sources:
- kind: remote
  url: fcitx:lm_sc.arpa-20260629.tar.zst
  ref: 06808333b9173e5374cf2cb5afc12d08f5625bf9abb536489cac376fc05f2e7f
- kind: remote
  url: fcitx:dict-20260907.tar.zst
  ref: fb75a179065e690dfc4559ce1807cbaf4fbe4f0111a5005615be9f435e6b9d76
- kind: local
  path: files/typing/pinyin-words-NOTICE.txt

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/tar.bst
- freedesktop-sdk.bst:components/zstd.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- rouge/boost-iostreams.bst
- rouge/fcitx5.bst
- rouge/libime.bst

variables:
  strip-binaries: ''
  licensedir: '%{datadir}/licenses/rouge-typing/pinyin-words'

config:
  build-commands:
  - tar --zstd --no-same-owner -xf lm_sc.arpa-20260629.tar.zst
  - tar --zstd --no-same-owner -xf dict-20260907.tar.zst
  - libime_slm_build_binary -s -a 22 -q 4 trie lm_sc.arpa zh_CN.lm
  - libime_pinyindict dict_sc.txt sc.dict
  - libime_pinyindict dict_extb.txt extb.dict
  install-commands:
  - install -Dm644 zh_CN.lm "%{install-root}%{libdir}/libime/zh_CN.lm"
  - install -Dm644 -t "%{install-root}%{datadir}/libime" sc.dict extb.dict
  - install -Dm644 pinyin-words-NOTICE.txt "%{install-root}%{licensedir}/NOTICE.txt"
  # The licence the maker states for both is the one of libime's own code.
  - install -Dm644 "%{datadir}/licenses/rouge-typing/libime/LGPL-2.1-or-later.txt" "%{install-root}%{licensedir}/LGPL-2.1-or-later.txt"
