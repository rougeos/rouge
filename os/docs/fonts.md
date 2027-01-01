# Fonts in the image

Task T373. Which fonts each image carries, where the preferences that choose among them live, and how to check them.

## What is where

- **The fonts** are freedesktop-sdk's, unchanged but for the emoji (below). Every image has those of freedesktop-sdk's platform (DejaVu, Liberation, GNU FreeFont and TeX Gyre among them; the lint job records how many each image has). Every image also has Noto and Noto CJK (`rouge/system.bst`, T172), below, and the SemiBold of Noto's sans families ("SemiBold" below). The TEST/dev image adds our emoji font in the place of the platform's (`rouge/emoji-font.bst`, T131), and the desktop's own, Rouge System's files (below) and Commit Mono, in `/usr/share/fonts/rouge` (`rouge/desktop-fonts.bst`, T341), from the repository's one copy in `kit/fonts/files`; the product images do not carry these three yet. A sandboxed app is shown `/usr/share/fonts`, so it has them too.
- **The preferences** are one fontconfig file of ours, `os/files/fonts/52-rouge-fonts.conf`, written by the desktop side (T251) and installed by `rouge/fonts.bst` in every image. It gives Noto for sans-serif, serif and emoji, Commit Mono for monospace and behind it Noto Sans Mono and DejaVu Sans Mono (D492), Noto for Arabic, Hebrew, Thai and Devanagari, and the Noto CJK variant of the text's language for Han (Japanese, Korean, Simplified, Traditional, Hong Kong; Simplified for bare `zh`). A family that an image lacks is passed over.
- **In the image** the file is `/usr/share/fontconfig/conf.avail/52-rouge-fonts.conf`, under `/usr` so that it is verified with the rest of the system. The link `/etc/fonts/conf.d/52-rouge-fonts.conf` points at it; fontconfig reads that folder. `/etc` is made again from the image at every start, so an update brings the link with it.
- **Its number**, 52, puts it after `50-user.conf` and `51-local.conf`: a person's own preferences (`fontconfig/fonts.conf` in their configuration folder) and the machine's `/etc/fonts/local.conf` come before ours, as long as they bind their families as strongly as ours does (`binding="same"` or `"strong"`). A plain `<alias><prefer>` binds weakly and loses to ours.
- **The font caches** are built when the image is made (`include/oci-image.yml`), against the folder times that the image keeps, so no program builds its own at its first call.
- **Each font folder's time follows from its content** (`os/files/oci/content-dates.py`, T1147). fontconfig holds a cache valid when the folder's time is exactly the one written in it, and of several valid ones takes the newest file. With one time for every folder of every image, a cache that a person or an app had made under an older image stayed valid after an update, won over the image's own, and hid the new fonts. The times are odd dates between 1977 and 2011; the same content gives the same time in every build. `normalize-layers` writes them into the layer, because `build-oci` gives every entry one time. The update that brought these times fetches 9 layers for them, once: 309 MB, about 98 MB compressed (x86_64 product image, before sealing). Later updates fetch nothing for them unless fonts change; a whole font folder added or removed fetches the 8 layers with fonts again, because each carries the time of `/usr/share/fonts`.
- **Each GStreamer plugin's time follows from its content** too (the same step, T1157): GStreamer reads a plugin anew only when its date or size differs from the person's list, so with one date for all a changed plugin of the same size kept its old entry. The first update with these times fetches the layers that hold plugins, once (not measured).
- **The caches carry only the name of the version that wrote them** (T1169). `fc-cache` also links them to the names older versions look for (9 to 11 beside 12). The platform 25.08 has fontconfig 2.17.1, which knows 281 languages, 58 fewer. For a font that supports one of the first new ones it reads beyond its own table and crashes, as Firefox and Zen did. So the image step removes the links. An app with an older fontconfig makes its own cache at its first start (1.4 MB; 0.1 to 0.8 s for 713 faces, measured on aarch64) and keeps it in its own folder.

## The languages of the first release

English, German, French, Spanish, Brazilian Portuguese, Italian, Simplified Chinese and Korean ([D262](../../decisions/D262-the-languages-of-the-first-release.md)). Before T172 the product images had no font for Chinese or Korean.

| freedesktop-sdk's element, as it comes | Files | On disk | Compressed (zstd, level 3) |
| --- | --- | --- | --- |
| `noto-cjk`: Sans and Serif, regular and bold | 4 | 93 MB | 70 MB |
| `noto-fonts`: every other script | 620 | 112 MB | 37 MB |

Measured on the aarch64 development image, 2026-12-27.

- **Why all of Noto CJK.** Each file holds the Japanese, Korean, Simplified, Traditional and Hong Kong shapes together. So Japanese and Traditional Chinese are drawn in their own shapes too, and never as empty boxes, though the system is not translated into them.
- **Why the other Noto fonts with it.** Noto CJK has Latin letters. Alone, it comes before the platform's DejaVu in our preferences, and drew English, French, Spanish, Portuguese and Italian.
- **Why both sets in every image now**, before the product images show a desktop: 93 MB and 112 MB on disk, 70 MB and 37 MB compressed. A person's image needs them on its first day. They hardly ever change, so an update does not fetch them again. One list for all images is simpler than a switch later.
- **No check limits an image's size.** The lint job records it (`image_bytes_uncompressed`); these two are the reason for about 205 MB of it.

## SemiBold

The design's weight 600. freedesktop-sdk's `noto-fonts` leaves out every `Semi` file, so a script drew its 600 as Bold. `rouge/noto-semibold.bst` (T374) adds, to every image, the SemiBold of each sans family (`NotoSans*`, `NotoKufi*`) that the image has in Regular and Bold and that the release has at that weight: 51 files, beside the others in `/usr/share/fonts/noto`. 7.4 MB on disk, 3.4 MB compressed (zstd, level 3).

- The source is the one `noto-fonts` pins, by the same ref: move the two together. The element stops the build when the number of files changes.
- Not added: serif, italic (600 italic stays Bold Italic), other weights, and CJK, which has no static SemiBold (Chinese, Japanese and Korean draw 600 as Bold). Our apps draw Thai and Korean with Rouge System's own files.
- Gunjala Gondi, New Tai Lue and Sora Sompeng draw 600 as Bold too (T2942). The release has the files, but each names itself a family of its own, such as "Noto Sans Sora Sompeng Semi", with the weight Bold or Regular. A program that asks for the family's 600 would never get it.

## The interface font

`Rouge System` is one name for an order (D232): Inter, a file of ours for Thai, one for Korean, then what `sans-serif` gives. Programs that are not ours ask for it as `system-ui`. Where the files come from is in `kit/fonts/README.md`. Our own apps are given the files by path (`KIT_FONT_SCRIPTS`, set by `kit-react` and by the framework's `kit-run`).

## Emoji

The TEST/dev image draws emoji with Noto 3D, chosen by the owner (T131), at the size of the Mac's. `rouge/emoji-font.bst` makes the font from Google's published one with `os/files/emoji-font/emoji-font.py`, which says what it changes and why. The product images keep freedesktop-sdk's flat font until they carry the desktop.

- **One file, one name.** It is installed over freedesktop-sdk's `/usr/share/fonts/noto-emoji/NotoColorEmoji.ttf` and keeps the family name, Noto Color Emoji, which programs ask for. A sandboxed app may see its own runtime's flat font beside it: fontconfig gives the higher version, ours (3.054 against 2.x), in whichever order the folders come (tried with 2.17).
- **It lands with the framework's switch.** In text under 24 points the Mac draws emoji larger than the text. A font cannot say that, so the framework's renderer does it (`rune::text::set_emoji_by_text_size`, `kit/patches/rune/README.md`). The font without the switch gives emoji that are too small in our apps; the switch with another font gives emoji that are too large. Other programs draw them at the text's size: 0.98 em, where the flat font's are 1.0 (Qt) to 1.17 em.
- **A line with an emoji is as high as one without**, at 12 to 28 px and scales 1, 1.25, 1.5 and 2, in our apps, GTK 4 (4.22, both its renderers) and Qt 6 (6.11), and emoji are drawn whole. One exception: in our apps, in a text of 12 to 16 points that is cut to its box, the tallest emoji lose one device pixel at the top at some scales, for they are larger than the text there. In Chromium (159), where a page sets no line height, such a line is one device pixel higher at some sizes: at 9 of those 28 with this font, at 1 with the flat one.
- **The published font cannot be used as it is**: GTK 4 cuts off the lower two fifths of each emoji, and Qt makes a line of 12 px text 176 px high ([upstream.md](upstream.md), "Observed, no patch").

To move to a new release: change the tag and the two `ref` lines in the element, run the script on the new file, and write the sum it gives in the element. The script stops when a number it counts on has changed. Then draw a line with and without an emoji in our own app, a GTK and a Qt program.

## Checking them

On a running TEST/dev image (`os/tools/mac-vm`, [mac-vm.md](mac-vm.md)):

```sh
fc-conflist | grep rouge                                # "+ /etc/fonts/conf.d/52-rouge-fonts.conf: Rouge: ..." when read
fc-match -f '%{family[0]}\n' sans-serif                 # Noto Sans
fc-match -f '%{family[0]}\n' 'sans-serif:lang=ja:charset=76f4'   # Noto Sans CJK JP: a Han character, in Japanese
```

A Han or script case needs one of its characters (`:charset=`), as a program drawing that text asks: with a family and a language alone, fontconfig answers with Noto Sans, the first family of the list.

To try a change to the file without building an image, copy it over the link on the VM (`/etc` is writable there, and the change is gone at the next start): `cp 52-rouge-fonts.conf /etc/fonts/conf.d/52-rouge-fonts.conf`.

Integration test F1 (`os/tests/integrity.py`, memory group; its guest side is `os/tests/fonts-guest.sh`) asks fc-match for every generic family, for a Han character in ja, ko, zh-cn, zh-tw, zh-hk and bare zh under each generic, and for an Arabic, Hebrew, Thai and Devanagari letter, and compares with what the file means. It asks for the interface font by both its names, for Thai, Korean and Han, and has Pango's own program (`pango-view`) draw three words in `system-ui`: the files it drew with are ours by their sha256. It also checks the link, that fontconfig writes nothing on stderr or in the journal, and that a first call builds no cache. With an old cache, made against other fonts (`os/tests/fonts-old-cache.sh`), it asks as a person, as a sandboxed app, and as an app whose fontconfig reads only its own caches: every font of the image is found and none that is gone. `base.yml`'s lint job checks the link, a clean read and the caches in every image, the product images included.

`os/tests/languages-guest.sh` asks for a text in each language of the first release, Traditional Chinese and Japanese: one font must have every character of it, for sans-serif, serif and monospace, and for Chinese, Japanese and Korean it must be the language's own variant. It also asks the C library for each language's regions. F1 runs it on the started TEST image; the lint job runs it in every image, and once more with Noto CJK taken away, where it must fail.

## Known limits

- Han text with no language at all, in a pattern with no family, gets the Korean variant: fontconfig's own `65-nonlatin.conf` puts it before the file's Simplified floor (F1 records the case; T251).
- An emoji with no family is drawn by DejaVu Sans, which has monochrome emoji, before Noto Color Emoji (F1 records it).
- `system-ui` gives Rouge System where the image carries its files (the TEST/dev image) and Noto Sans elsewhere.
- Apps on the app framework choose their fallback fonts through their renderer, not through this file (the desktop's T371).
