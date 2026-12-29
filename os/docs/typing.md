# Typing Korean and Chinese: what the image holds

For the desktop's side (spec of the line and the limits: `desktop/compositor/docs/proposals/input-methods.md`).
The base ships fcitx5 with Korean (libhangul) and Chinese by pinyin, in the TEST and dev images only; the
files are `os/elements/rouge/typing.bst`'s list, and G37 (`os/tests/typing-guest.py`) types with them.

## What the desktop turns on

- Add-ons: `dbus,dbusfrontend,keyboard,hangul,pinyin,punctuation`. Pinyin does not load without punctuation.
- Settings files are the desktop's (`engine_limits.rs`); fcitx5 reads none of the system's inside the limits.
- **Symbols and emoji among the words** are off by `SymbolsEnabled=False` in `conf/pinyin.conf`. Without it
  the second choice for nihao is 👋. To offer them again, say `SymbolsEnabled=True`, for instance from a
  setting of the person's. This release of pinyin has no `EmojiEnabled` key: a line with it changes nothing.

## Not in the image

The cloud pinyin add-on (it asks a server) is not built. Traditional Chinese from pinyin is not there: it
needs OpenCC and marisa as elements, `-DENABLE_OPENCC=ON` and the `chttrans` add-on.

## Size

Pinyin adds about 42 MB to `/usr`, 34.7 MB of it the language model. Packed (zstd -10) the model is 28.3 MB.
Cut models, made from the project's own file, out of 40 sentences whose first offer was right (MB packed):

| As shipped | No 3-word rows | Weak rows cut a little | Weak rows cut more | Both cuts |
| --- | --- | --- | --- | --- |
| 28.3, 37 | 17.6, 36 | 23.5, 37 | 18.7, 35 | 14.3, 33 |

The model is taken as shipped (`os/elements/rouge/pinyin-words.bst`).
