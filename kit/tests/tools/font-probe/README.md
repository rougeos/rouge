# The font probe

Which face a kit app draws each script in, on the machine it runs on (T251).

A line in each script that our own fonts (Inter, Fira Code) lack is drawn at 400, 500 and 600
(`lines.json`, drawn by `packages/components/test/app/fontProbe.tsx`):

- Japanese, Simplified and Traditional Chinese, and Korean;
- Arabic, Hebrew, Thai and Devanagari;
- emoji;
- the same three Han characters alone and beside kana, bopomofo and Hangul, to show which
  regional forms Han takes when the text has no language.

`probe.py` first starts the app as an app starts and takes a picture of each line. Then it starts
the app again for each candidate face, with that one face (copied and renamed) as the interface
font, and takes the same pictures. A line was drawn in the candidate whose pixels are the same.
The renderer is not asked anything, so the probe reads every pin the same way, the port to
upstream's head included. The candidates and the report are described at the top of `probe.py`.

`--only he,ar` draws those lines alone, so that their script's fallback is the first the app
loads. With the whole page, the emoji line loads the symbol families first, DejaVu Sans among
them, and the result differs.

`queries.py` asks fontconfig what the renderer at main's pin asks it, the same way (in process,
the script's sample characters, no FcDefaultSubstitute), and needs no session. It describes
fontique 0.12, the font library under main's renderer; the port to upstream's head has its own.

## In the build machine's box

    kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'
    kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh -- --only he,ar'

The branch must hold this folder and the app. For a branch that does not, such as the port's:

    kit/tests/tools/remote run kit/t042-rebase -- 'git fetch -q origin kit/t251-fonts && git checkout FETCH_HEAD -- tests/tools/font-probe packages/components/test/app/fontProbe.tsx && crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'

This needs a headless session and the box's fonts (`tests/ci/setup-fedora.sh`), which are
Fedora's, not the image's. The report and the pictures go to `tests/results/font-probe`.

## On the image

`run.sh --pack font-probe.tar` writes the bundle, `probe.py`, `queries.py` and `lines.json` to one
archive. Unpack it on the image and run the probe as the session's user, inside the session, with
the environment the image's `kit-react` wrapper sets (`KIT_ADDON`, `KIT_FONT_INTERFACE`,
`KIT_FONT_CODE`):

    python3 font-probe/probe.py --bundle font-probe/fontProbe.mjs --out /var/tmp/font-probe \
      --cli /usr/lib/rouge/kit/kit-react.mjs \
      --interface-fonts "$KIT_FONT_INTERFACE" --code-fonts "$KIT_FONT_CODE"

It needs python3, node, fc-list, fc-match and libfontconfig, and no Pillow. The window is
1000x440, to fit a laptop's screen at scale 1.
