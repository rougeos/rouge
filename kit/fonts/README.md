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
| `files/FiraCode-VF.ttf` | Fira Code, the code font (variable) | Fira Code 6.2 | `variable_ttf/FiraCode-VF.ttf` in `Fira_Code_v6.2.zip`, https://github.com/tonsky/FiraCode/releases/tag/6.2 | `04149681350f161aca538858b88d17443c586cacca83c165939a13423fe91a26` |
| `files/FiraCode-LICENSE.txt` | Fira Code's licence | Fira Code 6.2 | `LICENSE` at the tag 6.2 of https://github.com/tonsky/FiraCode | `1d41e10031ab125302780a05ec4c91d218e47db0c7e37cf315cce5e608cdc25c` |
| `files/RougeSystemThai.ttf` | Rouge System's Thai (variable), cut and renamed by `cut.py` (below) | Inter Thai 1.000, the form without loops | `fonts/Thai/variable/InterThaiLoopless[wght].ttf` in `inter-font-extensions-1.0.zip`, https://github.com/grab/inter-font-extensions/releases/tag/1.0; its SHA-256 is in `cut.py` | `2f846cfdd58a9f066a76889489886035fb82b650e892d767621aed83cd25ca2a` |
| `files/RougeSystemThai-LICENSE.txt` | Its license and notice, Inter Thai's | Inter Font Extensions 1.0 | `OFL.txt` in the same archive | `2cae9d54c660a1fb0cc3aee0ba4845c258b4f16c75fdfd23b9b182002d45ce45` |
| `files/RougeSystemKorean.ttf` | Rouge System's Hangul (variable), cut and renamed by `cut.py` (below) | Pretendard 1.3.9 | `public/variable/PretendardVariable.ttf` in `Pretendard-1.3.9.zip`, https://github.com/orioncactus/pretendard/releases/tag/v1.3.9; its SHA-256 is in `cut.py` | `cd7dfb522b9fe9575dd6b44584f41759caca07d8dc13d3d4aa04a054d86614db` |
| `files/RougeSystemKorean-LICENSE.txt` | Its license and notice, Pretendard's | Pretendard 1.3.9 | `LICENSE.txt` in the same archive | `b04538c9abec39a3db75108cf0af0fd9c77032fe8aa2cf38345b4d250e98e38e` |

The archives' own SHA-256: `Inter-4.1.zip`
`9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`, `Fira_Code_v6.2.zip`
`0949915ba8eb24d89fd93d10a7ff623f42830d7c5ffc3ecbf960e4ecad3e3e79`, `Pretendard-1.3.9.zip`
`04be351a74d6bf7d60c480a3087e51d185485d35a52023142af1df19eb8c428a`,
`inter-font-extensions-1.0.zip`
`263dc103f2261e247d3ead812b7f501382487508ec3c0b6cd0bc23880e026b3f`.

Each font is under the SIL Open Font License 1.1, whose text is beside it in `files/`.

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
