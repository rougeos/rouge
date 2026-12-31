# What the image holds of fcitx5 and its typing methods (task T2308; lot 1,
# Korean, and lot 2, Chinese by pinyin): the files of the lists below, taken
# from what the elements it stages under /typing-full install, and their
# license texts. Nothing that draws a window, asks the internet or starts by
# itself, no file for a bus, a session or a service: only the compositor starts
# it. The image test is G37 (os/tests/typing-guest.py), which holds the same
# list: change both together.
#
# Left out of what is installed besides the above: the add-ons that the
# compositor does not turn on; the data of those add-ons (unicode,
# quickphrase.d) and the default profiles of each language (default), for the
# compositor writes the profile itself; translations, icons, tools and files
# for builders. libhangul's table of Chinese characters is read by the Korean
# engine, whose key for it the compositor turns off until it can draw the list.
# Of pinyin's package: its table, stroke and full-width add-ons, the conversion
# to Traditional, the cloud pinyin (not built), the emoji data it does not
# read, the next-word prediction, and the tables of the other methods. Two
# files that look optional are not: pinyin does not load without pinyin/symbols
# and pinyin/chaizi.dict. The symbols and emoji it offers among the words are
# off by the compositor's settings (os/docs/typing.md).
#
# TEST and dev images only for now, with the compositor that starts it
# (os/files/product-absent).
kind: manual

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- filename: rouge/fcitx5.bst
  config:
    location: /typing-full
- filename: rouge/fcitx5-hangul.bst
  config:
    location: /typing-full
- filename: rouge/libhangul.bst
  config:
    location: /typing-full
- filename: rouge/nlohmann-json.bst
  config:
    location: /typing-full
- filename: rouge/boost-iostreams.bst
  config:
    location: /typing-full
- filename: rouge/libime.bst
  config:
    location: /typing-full
- filename: rouge/fcitx5-chinese-addons.bst
  config:
    location: /typing-full
- filename: rouge/pinyin-words.bst
  config:
    location: /typing-full

depends:
- freedesktop-sdk.bst:public-stacks/runtime-minimal.bst
# /usr/bin/bwrap, which the compositor starts it in.
- freedesktop-sdk.bst:components/bubblewrap.bst
- freedesktop-sdk.bst:components/expat.bst
- freedesktop-sdk.bst:components/libxkbcommon.bst
- freedesktop-sdk.bst:components/systemd-libs.bst
- freedesktop-sdk.bst:components/util-linux-libs.bst
- freedesktop-sdk.bst:components/xorg-data-xkeyboard-config.bst
# What libime and libIMEPinyin load besides.
- freedesktop-sdk.bst:components/zstd.bst

variables:
  strip-binaries: ''

config:
  install-commands:
  - |
    set -eu
    take() { # take PATH: that file or link, at the same place in the image
      install -d "%{install-root}$(dirname "$1")"
      cp -P --preserve=mode "/typing-full$1" "%{install-root}$1"
    }
    take "%{bindir}/fcitx5"
    for f in libFcitx5Config.so.6 libFcitx5Config.so.5.1.25 \
             libFcitx5Core.so.7 libFcitx5Core.so.5.1.25 \
             libFcitx5Utils.so.2 libFcitx5Utils.so.5.1.25 \
             libhangul.so.1 libhangul.so.1.1.0 \
             fcitx5/libdbus.so fcitx5/libdbusfrontend.so fcitx5/libhangul.so \
             libIMECore.so.0 libIMECore.so.1.1.18 libIMEPinyin.so.0 libIMEPinyin.so.1.1.18 \
             libboost_iostreams.so.1.90.0 libime/zh_CN.lm \
             fcitx5/libpinyin.so fcitx5/libpunctuation.so; do
      take "%{libdir}/$f"
    done
    for f in addon/dbus.conf addon/dbusfrontend.conf addon/hangul.conf addon/keyboard.conf \
             inputmethod/hangul.conf hangul/symbol.txt \
             addon/pinyin.conf addon/punctuation.conf inputmethod/pinyin.conf \
             punctuation/punc.mb.zh_CN punctuation/punc.mb.zh_HK punctuation/punc.mb.zh_TW \
             pinyin/symbols pinyin/chaizi.dict; do
      take "%{datadir}/fcitx5/$f"
    done
    take "%{datadir}/libhangul/hanja/hanja.txt"
    take "%{datadir}/libhangul/hanja/mssymbol.txt"
    take "%{datadir}/libime/sc.dict"
    take "%{datadir}/libime/extb.dict"
    install -d "%{install-root}%{datadir}/licenses/"
    cp -a "/typing-full%{datadir}/licenses/rouge-typing" "%{install-root}%{datadir}/licenses/"
