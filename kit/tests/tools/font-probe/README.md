# The font probe

Which face a kit app draws each script in, on the machine it runs on (T251).

A line in each script that our own fonts (Inter, Commit Mono) lack is drawn at 400, 500 and 600
(`lines.json`, drawn by `packages/components/test/app/fontProbe.tsx`):

- Japanese, Simplified and Traditional Chinese, and Korean;
- Arabic, Hebrew, Thai and Devanagari;
- emoji;
- the same three Han characters alone and beside kana, bopomofo and Hangul, to show which
  regional forms Han takes when the text has no language, or in the app's (`--language ja`): three
  characters that Noto Sans CJK draws in four ways (Japanese and Korean share the forms of many).

`probe.py` first starts the app as an app starts and takes a picture of each line. Then it starts
the app again for each candidate face, with a fontconfig that holds that one face (copied out of
its collection) and nothing else, and takes the same pictures: the line drawn the same way, by the
renderer's fallback, in the only face there is. A line was drawn in the candidate whose pixels are
the same. (Until T371 the candidate was the app's interface font instead: a path no app takes,
where Noto Sans Devanagari places its i-sign differently, so no face matched that line.)
The renderer is not asked anything, so the probe reads every pin the same way, the port to
upstream's head included. The candidates and the report are described at the top of `probe.py`.

`--only he,ar` draws those lines alone, so that their script's fallback is the first the app
loads. With the whole page, the emoji line loads the symbol families first, DejaVu Sans among
them, and the result differs. `--only forms --language ja` draws the Han characters alone, in an app
whose language is Japanese.

`queries.py` asks fontconfig what the renderer asks it, the same way (in process: the family
sans-serif, the script's sample characters, FcConfigSubstitute, FcDefaultSubstitute, FcFontSort),
and needs no session. `--no-family` asks without the family, as the renderer did before our patch
(kit/patches/rune, "Text: the script fallback asks for sans-serif").

## In the build machine's box

    kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'
    kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh -- --only he,ar'

The branch must hold this folder and the app. For a branch that does not, such as the port's:

    kit/tests/tools/remote run kit/t042-rebase -- 'git fetch -q origin kit/t251-fonts && git checkout FETCH_HEAD -- tests/tools/font-probe packages/components/test/app/fontProbe.tsx && crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'

This needs a headless session and the box's fonts (`tests/ci/setup-fedora.sh`), which are
Fedora's, not the image's. The report and the pictures go to `tests/results/font-probe`.

## On the image's fonts, in the workflow

The behaviour part `image-fonts` (`packages/components/test/image_fonts.py`, shard 3) runs the
probe with the image's own fonts and fontconfig files and nothing else, and fails a line not drawn
in the face we intend. The workflow reads them from the published dev image, pinned by digest in
`tests/ci/image_fonts.py`, once per digest and architecture, and carries them between runs as a
workflow artifact. On the remote machine:

    kit/tests/tools/remote run BRANCH -- 'python3 tests/ci/image_fonts.py pull /tmp/f && python3 tests/ci/image_fonts.py unpack /tmp/f && crates/node-host/build-addon.sh >/dev/null && eval "$(tests/lib/session.sh start 1)" && python3 packages/components/test/image_fonts.py'

## On the image

`run.sh --pack font-probe.tar` writes the bundle, `probe.py`, `queries.py` and `lines.json` to one
archive. Unpack it on the image and run the probe as the session's user, inside the session, with
the environment the image's `kit-react` wrapper sets (`KIT_ADDON`, `KIT_FONT_INTERFACE`,
`KIT_FONT_CODE`, `KIT_FONT_SCRIPTS`, whose files the probe tries as faces too):

    python3 font-probe/probe.py --bundle font-probe/fontProbe.mjs --out /var/tmp/font-probe \
      --cli /usr/lib/rouge/kit/kit-react.mjs \
      --interface-fonts "$KIT_FONT_INTERFACE" --code-fonts "$KIT_FONT_CODE"

It needs python3, node, fc-list, fc-match and libfontconfig, and no Pillow. The window is
1000x440, to fit a laptop's screen at scale 1.
