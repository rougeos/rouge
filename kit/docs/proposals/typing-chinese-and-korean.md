# Typing Chinese and Korean (T1922)

**Status:** decided by the owner on 2026-12-28 ([D263](../../../decisions/D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md)): fcitx5, if all it shows can be drawn in our look; Simplified and Traditional; Control-Space alone, and an item in the menu bar with more than one method. Nothing is built. Sources read on 2026-12-26.

How sure each claim is: **[S]** read at the source, **[M]** measured by us, **[R]** reported by others, **[J]** my judgement.

**In short.** I would ship fcitx5, an open input framework, with three engines, under our own look and Settings. All are LGPL programs beside our code. There were [three choices](#the-three-choices-as-they-were-put-to-the-owner).

## 1. How it works

```
 You press keys:            g  k  s   (Korean)        n i h a o   (Chinese)
          |
 Our compositor             hands the keys to the engine first
          |
 Engine (others' code)      builds 한, or looks "nihao" up in its
          |                 word list and offers 你好, 拟好, ...
 Our compositor             puts the list beside the cursor, and
          |                 hands the finished text on
 The app                    shows the unfinished text underlined,
                            then the finished text
```

Korean letters fold into syllables by rule. Chinese is guessed from sound, so quality depends on the word list and on statistics of which words follow which.

Ours: everything here but the engine and its word list.

## 2. The engines

| Engine | For | License: code / words | Disk | Needs | Latest | Learns, and where |
| --- | --- | --- | --- | --- | --- | --- |
| [libhangul][hg] | Korean | LGPL-2.1+ / Hanja list BSD-3 [S][hgl] | 6.5 MB | nothing | 0.2.0, 2025-05; commits this month | nothing [J] |
| [libime][li] (fcitx5's pinyin) | Simplified; table methods (Cangjie) | LGPL-2.1+ / LGPL-2.1+ [S][lil] | 57 MB | fcitx5's base library, Boost | 1.1.18; commits this week | yes, the person's data folder [S][lip] |
| [librime][ri] (Rime) | pinyin, zhuyin, Cangjie | BSD-3 / standard lists LGPL-3, the popular [rime-ice][ice] GPL-3 only [S] | 4 MB and about 20 MB of lists | Boost, LevelDB, marisa, OpenCC, yaml-cpp [S] | 1.19.0, 2026-12 | yes, its own folder [J] |
| [libpinyin][lp] (Ubuntu's usual) | Simplified, zhuyin | **GPL-3+** / no separate license found [S][lpl] | 41 MB | GLib, Kyoto Cabinet | 2.11.92, 2026-09 | yes, `~/.cache` [S][lpc] |
| [libchewing][ch] | zhuyin (Traditional) | LGPL-2.1+ [S] | 7 MB | SQLite | 0.13.1, 2026-07 | yes [J] |

Sizes are one distribution's x86_64 packages ([package search][arch]) [R]. **Memory: not measured.** None needs the network; each is a small open project.

What they type well and badly (thin evidence):

- **Korean.** libhangul is what both common frameworks use, with two-set and three-set layouts [J]. It does not predict. Reports are about order: a space landing before the last syllable in some apps ([1][kr1], [2][kr2]) [R].
- **libime.** It forgives neighboring-key typos, but its statistics are small and dated, so long sentences go wrong more often ([a project that sells a bigger model][wx]) [R]. **The origin of its word list must be settled before we ship it.** (A claim about that origin stood here; the page cited for it does not hold it, and it is taken out.)
- **Rime.** Very adjustable, set up by editing files. With rime-ice it is what enthusiasts pick [J]. Without an extra model its long sentences are no better ([same page][wx]) [R].
- **libpinyin.** Reported weak on long sentences ([a third party's tool][imd]) [R].

**Traditional Chinese** needs zhuyin (libchewing or Rime), pinyin with Traditional output (plus OpenCC, Apache-2.0, 22 MB of tables) and Cangjie (a table in libime, or [Rime's][cj], LGPL-3).

## 3. The framework question

| | (a) An existing framework, unchanged | (b) The libraries behind our own service | (c) Our own engine |
| --- | --- | --- | --- |
| The person gets | What Linux users know, in our look | Only what we have written | The same, later |
| We maintain | Packages, the look, Settings | All behavior: candidates, punctuation, full-width, learning, forgetting | For Korean a small composer; for Chinese a decoder, word list and statistics |
| Apps reached | As in section 4 | The same | The same |
| Qt 5 and X11 apps (GTK 3 needs no plugin) | A plugin and an X11 server exist; letting sandboxed apps reach them is our work | We write them too | We write them too |
| Someone switching loses | Little | Their engine's settings and add-ons | Everything |
| Code that sees typing | Large, others' | Smallest around others' engines | All ours |

(c) is realistic for Korean only [J]. Under (b) the libraries are not the whole engine: fcitx5 has another 100 KB of pinyin code on top of libime ([file][lip]) [S]. A word list of our own is a project in itself [J].

The two frameworks for (a):

| | [fcitx5][f5] 5.1.25 | [IBus][ib] 1.5.35 |
| --- | --- | --- |
| Framework | LGPL-2.1+ | LGPL-2.1+ |
| Engine add-ons | LGPL-2.1+ in the source files [S] (one distribution labels two GPL-2+) | Hangul GPL-2, pinyin GPL-3, Rime GPL-3 [S] |
| Modern protocol | yes [S][f5w] | yes [S][ibw], recent [R][ibn] |
| Weight | 19 MB | 160 MB as that distribution builds it |

**My pick: fcitx5** with its Hangul, pinyin and chewing add-ons. It is lighter, permits more, and covers Japanese later. The sources our base is built from hold only the two frameworks' client libraries [S], so we add about ten packages, Boost the largest [J]: about 120 MB with engines and tables, before Boost and fonts.

## 4. The way to the apps

Three Wayland protocols:

- **`text-input-v3`**, app to compositor: here is a field, its cursor and its kind; here is unfinished or finished text.
- **`input-method-v2`**, engine to compositor. Not in the official set; a successor is [experimental][wp] [R].
- **`virtual-keyboard`**, engine to compositor: hands back keys it does not want. Whoever holds it can type anywhere.

Our compositor has none of them yet [S].

| App | What we know |
| --- | --- |
| Ours | The renderer speaks text-input-v3 [S]; an [earlier proof](../../../specs/02-desktop-environment.md) typed pinyin with the list under the cursor |
| GTK 3, Qt 6, Firefox, Chromium, Electron | Took inserted text this way ([trials][ti], sections 10 and 13) [M]. Composing is untried |
| GTK 4 | The same, but once offered it stops making accents itself, so the engine or the desktop has to [M] |
| Qt 5 | Speaks an older protocol; needs a plugin [J] |
| X11 apps | Nothing without more work. I saw no input-method code in [our bridge][xs] [J], and each app has its own X server |

**The accents question (T332) is part of this.** Offer the protocol only to someone who has added Chinese or Korean. Everyone else types exactly as today [J]. An app opened before the language was added may need reopening [J].

**Still untried:** composing with any engine under our compositor; GTK 4 with the engine making accents; the order of finished text and the key after it (a Korean space follows most words, and we saw [text and keys swap][ti] at machine speed [M]); where the list appears; terminals, games, LibreOffice, sandboxed apps.

## 5. Privacy

An engine sees what is typed.

- It runs as the person, in a service of its own, with **no network** and one writable folder, in their encrypted settings, which agents do not reach by default.
- The compositor gives the engine's two protocols only to the engine, known by how it was started, never by name.
- Password fields: our fields never ask for composing [S]; the compositor refuses it for any field marked as a password. **A field that does not say so is not protected**, such as a password prompt in a terminal. There the keys pass through the engine, which might learn them.
- The lock and sign-in screens: no engine.
- No typed text, candidate or learned word in any log. Text around the cursor is dropped [J]; the cost is weaker guesses and no re-converting of finished text.
- Learned words are a history of the person's writing.
- **No cloud suggestions.** Both frameworks' pinyin can, and has it off [S]; we leave it out. Cost: worse on names, new words and long sentences in Chinese; little in Korean [J].
- Script add-ons (Lua) stay out.
- The person's other programs could talk to fcitx5 over the session bus [J]. Both outside readers review this.

## 6. The person's side

**Switching.** On a Mac: Caps Lock, Control-Space or the Globe key ([Apple][ap]) [R]. On Windows: Windows-Space, and Shift for Chinese/English inside pinyin ([Microsoft][ms]) [R]. Phones have a globe key, and Korean PC keyboards a 한/영 and a 한자 key [J]. Command-Space is our launcher.

- **Menu bar:** nothing with one method; with more, `A`, `한`, `拼` or `ㄅ`, and a menu.
- **Settings, Keyboard:** add and remove methods, the switch key, two-set or three-set, fuzzy pinyin, Simplified or Traditional, clear learned words.
- **First start:** choosing Korean or Chinese adds its method beside a Latin one.
- **Two people (D421):** each has their own methods, switch key and learned words.
- **Sign-in:** passwords are typed in Latin letters. Passwords are set in password fields, so they cannot contain composed text.
- **Setup:** before an account exists there is no engine, so the name is typed in Latin letters and can be changed later [J].

## 7. What we ask of others

- **Base:** the engine packages; Chinese fonts in product images (Noto CJK is only in the test image, [fonts](../../../os/docs/fonts.md)) [S]; a sandboxed user service.
- **Compositor:** the three protocols, placing the list, offering per person, refusing passwords.
- **Framework.** Right by reading [S]: unfinished text is underlined, thicker for the part being converted; the cursor's place is sent; password fields are left alone; the app's own inserts wait. Two gaps: unfinished text is not part of the field's value, so a search as you type misses the last Korean syllable until the next key; and no surrounding text is sent. Not tried with an engine under our compositor.

## 8. Order of work

| Piece | After it, a person has |
| --- | --- |
| 1. Compositor protocols and a test engine; our apps and the toolkits tried | Nothing yet; the unknowns are answered |
| 2. Korean | Types Korean |
| 3. Simplified pinyin and the candidate list | Types Chinese |
| 4. Menu bar, Settings, first start | Sets it up without help |
| 5. Zhuyin, Traditional, Cangjie | Types Traditional Chinese |
| 6. X11 and Qt 5 apps | Types in old apps too |

Piece 1 decides the date: key order and GTK 4 may need work we cannot size yet.

## What I did not find out

- Memory use of any engine. A short trial on a hosted runner would tell.
- Where libime's and libpinyin's word lists and statistics come from.
- Independent measurements of pinyin quality, or native speakers' view. Someone who types these daily should try ours.
- How fcitx5 behaves with our own candidate list (it has an interface for that, [kimpanel][kp]) or how much can be built without X11 and Qt.
- Whether GPL-3 or LGPL-3 terms about locked devices touch a verified image.

## The three choices, as they were put to the owner

Answered on 2026-12-28 ([D263](../../../decisions/D263-chinese-and-korean-are-typed-with-fcitx5-in-our-look.md)): the first as recommended, with the condition on its look; the second as recommended; for the third, Control-Space only.

**1. What do we ship to do the typing?**

- **fcitx5 with its engines (my pick).** Soonest and best behaved. LGPL-2.1+ programs, separate from our code; shipping them means offering their source, including our changes to them. A lot of others' code sees typing, shut off from the network.
- **Our own service around libhangul and a Chinese library.** Less code and all of its behavior ours. Much longer. It would still use LGPL libraries, linked as replaceable libraries.
- **IBus.** The other known framework. Its engines are **GPL**.

**2. Which Chinese can be typed in the first release?** (Which translations is T1923.)

- **Simplified and Traditional (my pick).** With fcitx5 Traditional is one more engine and some tables; it needs its own testing.
- **Simplified only,** Traditional later.

**3. How does a person switch?**

- **As on a Mac (my pick).** With a Chinese or Korean method added, Caps Lock switches between it and Latin letters; Control-Space too, and the 한/영 key where there is one. Caps Lock no longer locks capitals on a tap.
- **Control-Space only.** Caps Lock stays as it is; apps that use Control-Space lose it.

[hg]: https://github.com/libhangul/libhangul
[hgl]: https://metadata.ftp-master.debian.org/changelogs/main/libh/libhangul/stable_copyright
[li]: https://github.com/fcitx/libime
[lil]: https://github.com/fcitx/libime/blob/master/REUSE.toml
[lip]: https://github.com/fcitx/fcitx5-chinese-addons/blob/master/im/pinyin/pinyin.cpp
[ri]: https://github.com/rime/librime
[ice]: https://github.com/iDvel/rime-ice
[cj]: https://github.com/rime/rime-cangjie
[lp]: https://github.com/libpinyin/libpinyin
[lpl]: https://metadata.ftp-master.debian.org/changelogs/main/libp/libpinyin/stable_copyright
[lpc]: https://github.com/libpinyin/ibus-libpinyin/blob/main/src/PYLibPinyin.cc
[ch]: https://codeberg.org/chewing/libchewing
[arch]: https://archlinux.org/packages/
[kr1]: https://github.com/libhangul/ibus-hangul/issues/42
[kr2]: https://issues.chromium.org/issues/407930251
[wx]: https://github.com/luosc/fcitx5-wanxiang-lm
[imd]: https://github.com/haonan-ai/imedoc
[f5]: https://github.com/fcitx/fcitx5
[f5w]: https://github.com/fcitx/fcitx5/blob/master/src/frontend/waylandim/waylandimserverv2.cpp
[ib]: https://github.com/ibus/ibus
[ibw]: https://github.com/ibus/ibus/blob/main/client/wayland/ibuswaylandim.c
[ibn]: https://fedoraproject.org/wiki/Changes/IBus_1.5.32
[wp]: https://www.phoronix.com/news/Wayland-Protocols-1.46
[ti]: ../../../desktop/compositor/docs/proposals/text-insert.md
[xs]: https://github.com/Supreeeme/xwayland-satellite
[ap]: https://support.apple.com/guide/mac-help/mchlp1406
[ms]: https://support.microsoft.com/en-us/windows/microsoft-simplified-chinese-ime-9b962a3b-2fa4-4f37-811c-b1886320dd72
[kp]: https://github.com/fcitx/fcitx5/tree/master/src/ui/kimpanel
