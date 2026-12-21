# The font probe

Which face a kit app draws each script in, on the machine it runs on (T251).

A line in each script that our own fonts (Inter, Fira Code) lack is drawn at 400, 500 and 600
(`lines.json`, drawn by `packages/components/test/app/fontProbe.tsx`):

- Japanese, Simplified and Traditional Chinese, and Korean;
- Arabic, Hebrew, Thai and Devanagari;
- emoji.

`probe.py` first starts the app as an app starts and takes a picture of each line. Then it starts
the app again for each candidate face, with that one face as the interface font, and takes the
same pictures. A line was drawn in the candidate whose ink is the same, pixel for pixel. The
renderer is not asked anything, so the probe reads every pin the same way. The candidates and the
report are described at the top of `probe.py`.

## In the build machine's box

    kit/tests/tools/remote run BRANCH -- 'crates/node-host/build-addon.sh >/dev/null && tests/tools/font-probe/run.sh'

This needs a headless session and the box's fonts (`tests/ci/setup-fedora.sh`). The report and
the pictures go to `tests/results/font-probe`.

## On the image

`run.sh --pack font-probe.tar` writes the bundle, `probe.py` and `lines.json` to one archive.
Unpack it on the image and run the probe as the session's user, inside the session. The command
line, the native module and our fonts are the image's own:

    KIT_ADDON=/usr/lib/rouge/kit/kit_node_host.node python3 font-probe/probe.py \
      --bundle font-probe/fontProbe.mjs --out /var/tmp/font-probe \
      --cli /usr/lib/rouge/kit/kit-react.mjs \
      --interface-fonts /usr/lib/rouge/kit/fonts/InterVariable.ttf:/usr/lib/rouge/kit/fonts/InterVariable-Italic.ttf \
      --code-fonts /usr/lib/rouge/kit/fonts/FiraCode-VF.ttf

It needs python3, node, fc-list and fc-match, and no Pillow.
