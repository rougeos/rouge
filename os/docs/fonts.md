# Fonts in the image

Task T373. Which fonts each image carries, where the preferences that choose among them live, and how to check them.

## What is where

- **The fonts** are freedesktop-sdk's, unchanged. Every image has those of freedesktop-sdk's platform (DejaVu, Liberation, GNU FreeFont and TeX Gyre among them; the lint job records how many each image has). The TEST/dev image adds Noto, Noto CJK and Noto Color Emoji (`oci/test/stack.bst`, T231), and the desktop's own, Rouge System's files (below) and Fira Code, in `/usr/share/fonts/rouge` (`rouge/desktop-fonts.bst`, T341), from the repository's one copy in `kit/fonts/files`; the product images do not carry them yet. A sandboxed app is shown `/usr/share/fonts`, so it has them too.
- **The preferences** are one fontconfig file of ours, `os/files/fonts/52-rouge-fonts.conf`, written by the desktop side (T251) and installed by `rouge/fonts.bst` in every image. It gives Noto for sans-serif, serif, monospace and emoji, Noto for Arabic, Hebrew, Thai and Devanagari, and the Noto CJK variant of the text's language for Han (Japanese, Korean, Simplified, Traditional, Hong Kong; Simplified for bare `zh`). A family that an image lacks is passed over, so in the product images the platform's fonts still answer.
- **In the image** the file is `/usr/share/fontconfig/conf.avail/52-rouge-fonts.conf`, under `/usr` so that it is verified with the rest of the system. The link `/etc/fonts/conf.d/52-rouge-fonts.conf` points at it; fontconfig reads that folder. `/etc` is made again from the image at every start, so an update brings the link with it.
- **Its number**, 52, puts it after `50-user.conf` and `51-local.conf`: a person's own preferences (`fontconfig/fonts.conf` in their configuration folder) and the machine's `/etc/fonts/local.conf` come before ours, as long as they bind their families as strongly as ours does (`binding="same"` or `"strong"`). A plain `<alias><prefer>` binds weakly and loses to ours.
- **The font caches** are built when the image is made (`include/oci-image.yml`), against the folder times that the image keeps, so no program builds its own at its first call.
- **Each font folder's time follows from its content** (`os/files/oci/content-dates.py`, T1147). fontconfig holds a cache valid when the folder's time is exactly the one written in it, and of several valid ones takes the newest file. With one time for every folder of every image, a cache that a person or an app had made under an older image stayed valid after an update, won over the image's own, and hid the new fonts. The times are odd dates between 1977 and 2011; the same content gives the same time in every build. `normalize-layers` writes them into the layer, because `build-oci` gives every entry one time. The update that brought these times fetches 9 layers for them, once: 309 MB, about 98 MB compressed (x86_64 product image, before sealing). Later updates fetch nothing for them unless fonts change; a whole font folder added or removed fetches the 8 layers with fonts again, because each carries the time of `/usr/share/fonts`.
- **Each GStreamer plugin's time follows from its content** too (the same step, T1157): GStreamer reads a plugin anew only when its date or size differs from the person's list, so with one date for all a changed plugin of the same size kept its old entry. The first update with these times fetches the layers that hold plugins, once (not measured).
- **The caches carry only the name of the version that wrote them** (T1169). `fc-cache` also links them to the names older versions look for (9 to 11 beside 12). The platform 25.08 has fontconfig 2.17.1, which knows 281 languages, 58 fewer. For a font that supports one of the first new ones it reads beyond its own table and crashes, as Firefox and Zen did. So the image step removes the links. An app with an older fontconfig makes its own cache at its first start (1.4 MB; 0.1 to 0.8 s for 713 faces, measured on aarch64) and keeps it in its own folder.

## The interface font

`Rouge System` is one name for an order (D232): Inter, a file of ours for Thai, one for Korean, then what `sans-serif` gives. Programs that are not ours ask for it as `system-ui`. Where the files come from is in `kit/fonts/README.md`. Our own apps are given the files by path (`KIT_FONT_SCRIPTS`, set by `kit-react` and by the framework's `kit-run`).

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

## Known limits

- Han text with no language at all, in a pattern with no family, gets the Korean variant: fontconfig's own `65-nonlatin.conf` puts it before the file's Simplified floor (F1 records the case; T251).
- An emoji with no family is drawn by DejaVu Sans, which has monochrome emoji, before Noto Color Emoji (F1 records it).
- `system-ui` gives Rouge System where the image carries its files (the TEST/dev image) and Noto Sans elsewhere.
- Apps on the app framework choose their fallback fonts through their renderer, not through this file (the desktop's T371).
