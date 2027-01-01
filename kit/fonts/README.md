# Fonts

The framework's interface and code fonts, committed so that no build or check downloads them
(D97). The launcher (`packages/cli/node/launch.mjs`) passes them to every app through
`KIT_FONT_INTERFACE`, `KIT_FONT_CODE` and `KIT_FONT_SCRIPTS`; a missing file means a broken
checkout.

| File | What | Version | From | SHA-256 |
| --- | --- | --- | --- | --- |
| `files/InterVariable.ttf` | Inter, the interface font (variable, upright) | Inter 4.1 | `InterVariable.ttf` in `Inter-4.1.zip`, https://github.com/rsms/inter/releases/tag/v4.1 | `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf` |
| `files/InterVariable-Italic.ttf` | Inter, italic | Inter 4.1 | `InterVariable-Italic.ttf` in the same archive | `d6f1f6a172d9e588438db9f986fd5cfad7b30f644374080a8a9d4d91e344586f` |
| `files/Inter-LICENSE.txt` | Inter's licence | Inter 4.1 | `LICENSE.txt` in the same archive | `262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a` |
| `files/CommitMono-VF.ttf` | Commit Mono, the code font (variable: weight and italic) | 1.143 | `src/fonts/fontlab/CommitMonoV143-VF.ttf` at commit `d407cd2bf8e01ca1db70544052fbbb9606406c3b` of https://github.com/eigilnikolajsen/commit-mono (the release holds 400 and 700 alone) | `98de9a901163a769812c3cf2f1b86d63a98a9ced6720d747aa6652688407c34f` |
| `files/CommitMono-LICENSE.txt` | Its license | 1.143 | `CommitMono-1.143/license.txt` in `CommitMono-1.143.zip`, https://github.com/eigilnikolajsen/commit-mono/releases/tag/v1.143 | `2e2dc937707819086e7631d02e6183fbe52316a89da0a611d9b09d3be7d4bd72` |
| `files/RougeSystemThai.ttf` | Rouge System's Thai (variable), cut and renamed by `cut.py` (below) | Inter Thai 1.000, the form without loops | `fonts/Thai/variable/InterThaiLoopless[wght].ttf` in `inter-font-extensions-1.0.zip`, https://github.com/grab/inter-font-extensions/releases/tag/1.0; its SHA-256 is in `cut.py` | `2f846cfdd58a9f066a76889489886035fb82b650e892d767621aed83cd25ca2a` |
| `files/RougeSystemThai-LICENSE.txt` | Its license and notice, Inter Thai's | Inter Font Extensions 1.0 | `OFL.txt` in the same archive | `2cae9d54c660a1fb0cc3aee0ba4845c258b4f16c75fdfd23b9b182002d45ce45` |
| `files/RougeSystemKorean.ttf` | Rouge System's Hangul (variable), cut and renamed by `cut.py` (below) | Pretendard 1.3.9 | `public/variable/PretendardVariable.ttf` in `Pretendard-1.3.9.zip`, https://github.com/orioncactus/pretendard/releases/tag/v1.3.9; its SHA-256 is in `cut.py` | `cd7dfb522b9fe9575dd6b44584f41759caca07d8dc13d3d4aa04a054d86614db` |
| `files/RougeSystemKorean-LICENSE.txt` | Its license and notice, Pretendard's | Pretendard 1.3.9 | `LICENSE.txt` in the same archive | `b04538c9abec39a3db75108cf0af0fd9c77032fe8aa2cf38345b4d250e98e38e` |

The archives' own SHA-256: `Inter-4.1.zip`
`9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`, `Pretendard-1.3.9.zip`
`04be351a74d6bf7d60c480a3087e51d185485d35a52023142af1df19eb8c428a`,
`inter-font-extensions-1.0.zip`
`263dc103f2261e247d3ead812b7f501382487508ec3c0b6cd0bc23880e026b3f`.

Commit Mono's archive: `CommitMono-1.143.zip`
`f7d1f26a7c7554800a996f76f5d706bf0648b936ca2a66b5bc4d46e3a2c49ed0`.

Each font is under the SIL Open Font License 1.1, whose text is beside it in `files/`, but DejaVu,
which is under the terms of Bitstream Vera, beside it too.

## Behind the code font

What Commit Mono lacks is drawn in Noto Sans Mono, and what that lacks too in DejaVu Sans Mono
(D492). The order is named in the renderer (`crates/backend-rune`, `MONO_BEHIND`), in the theme
(`design/theme.css`) and in the image's font preferences. An app reads the two only once it draws code
text or a terminal (`crates/backend-rune/src/code_font.rs`). The image has both fonts, and these are
the same versions: `noto-monthly-release-2026.12.01` (Noto Sans Mono 2.014) and DejaVu 2.37. The
files below are for apps under development on macOS, which has neither: the CLI passes them there
alone, and no package or image for Linux has them (`tests/ci/mac_fonts.py`). When the base moves
either font, move these with it.

Where the order does not hold (measured 2026-12-31 with the image's fonts): an unsandboxed
Chromium takes a serif font for a character that Commit Mono lacks, before it asks for the order
(the image has no such browser; Firefox follows the order). A Flatpak app reads the image's font
files but not its rules: there "monospace" is its runtime's font, the name `Commit Mono` matches
nothing (the file's own name, `CommitMonoV143`, does), and what Commit Mono lacks is the
runtime's choice (DejaVu Sans Mono as measured).

| File | What | Version | From | SHA-256 |
| --- | --- | --- | --- | --- |
| `files/mac/NotoSansMono-Regular.ttf` | Noto Sans Mono Regular (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-Regular.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `65b5e2b2c4a1fba9ae8be1f026cb35b03dcb8886d9b2a4147054fde12f7e767d` |
| `files/mac/NotoSansMono-Bold.ttf` | Noto Sans Mono Bold (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-Bold.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `a21ea0ba6ea49fda7b34ca39a504b487f1130885d36e1a4f9f4255b3ba6994bc` |
| `files/mac/NotoSansMono-LICENSE.txt` | Its license (SIL OFL 1.1) | 2.015 | `OFL.txt` in `NotoSansMono-v2.015.zip` | `cee9892f9f0cc8fe882c9e9537ee6a89621d86ee7ceaf70b02e2b2b1c25c061a` |
| `files/mac/DejaVuSansMono.ttf` | DejaVu Sans Mono Book | 2.37 | `ttf/DejaVuSansMono.ttf` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `b4a6c3e4faab8773f4ff761d56451646409f29abedd68f05d38c2df667d3c582` |
| `files/mac/DejaVuSansMono-Bold.ttf` | DejaVu Sans Mono Bold | 2.37 | `ttf/DejaVuSansMono-Bold.ttf` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `bce60f1b4421acd9ea51ba6623d7024ecbe6817a953e3654df62a5e6bdf8f769` |
| `files/mac/DejaVuSansMono-LICENSE.txt` | Its license (not OFL: the Bitstream Vera terms) | 2.37 | `LICENSE` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `7a083b136e64d064794c3419751e5c7dd10d2f64c108fe5ba161eae5e5958a93` |

To update one: replace the file (and its licence text if it changed) with the new release's,
write its version, source and SHA-256 here, and commit both in one commit. Every picture the
checks compare may change with it.

## Rouge System: the files for one script

The interface font is Rouge System, one name for an order (D232): Inter, then a file for Thai, then
one for Korean, then the system's fonts, Noto on our image. The file for a script is given to an app
in `KIT_FONT_SCRIPTS` and is opened only when a text to draw holds that script
(`crates/backend-rune/src/script_fonts.rs`), so an app without Korean on screen never reads Korean's.

`cut.py` makes these files from their projects' releases. It keeps the characters the file is there
for, drops the rest, and gives the file a name of ours. Outlines, weights and line metrics are the
source's. The same release and the same fonttools give the same bytes.

Thai keeps the characters Inter lacks. Its project draws the letters in two forms, with their loops
(the small circle many Thai letters start with) and without; ours is the form without them. Its license
reserves no name.

Korean keeps Hangul alone: the source's kana, full-width forms and Chinese and Japanese punctuation
go too, so that a Japanese sentence stays in one font. The source's license reserves its name,
Pretendard, for the unmodified font: our file does not carry it, only the license text beside it.

To make one again, for a new release of its project or a change of the cut:

1. In a Linux machine or a container, not on a person's own system: `python3 -m venv venv` and
   `venv/bin/pip install fonttools==4.69.1` (the version `cut.py` names).
2. Download the release, check its SHA-256, and write the font file's in `cut.py`.
3. `venv/bin/python cut.py korean PretendardVariable.ttf files/RougeSystemKorean.ttf`, twice, to
   two places: the two are the same bytes.
4. `venv/bin/python cut.py check korean PretendardVariable.ttf files/RougeSystemKorean.ttf`: it
   compares every kept character with the source's, and says what differs.
   For Thai the same two, with `thai`, `InterThaiLoopless[wght].ttf` and `files/RougeSystemThai.ttf`.
5. Write the version, the source and the SHA-256 above, and commit them with the file.
