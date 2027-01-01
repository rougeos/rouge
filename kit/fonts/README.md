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

## Monospace candidates (preview only, T2870)

This branch alone, until the owner picks. Each is under the SIL Open Font License 1.1, DejaVu excepted.

| File | What | Version | From | SHA-256 |
| --- | --- | --- | --- | --- |
| `files/JetBrainsMono-VF.ttf` | JetBrains Mono (variable) | 2.304 | `fonts/variable/JetBrainsMono[wght].ttf` in `JetBrainsMono-2.304.zip`, https://github.com/JetBrains/JetBrainsMono/releases/tag/v2.304 | `662a196d58f1183bf2d77428b6d5283fe3f45161ab021bea4036bc98e5cac016` |
| `files/JetBrainsMono-LICENSE.txt` | Its license | 2.304 | `OFL.txt` in the same archive | `30f0c136e3c88e422d0791acd97238870f9054a9729bc34cf2ff0d4ed8cac4ad` |
| `files/GeistMono-VF.ttf` | Geist Mono (variable) | 1.900 (release v1.10.0) | `geist-font/GeistMono/variable/GeistMono[wght].ttf` in `geist-font-v1.10.0.zip`, https://github.com/vercel/geist-font/releases/tag/v1.10.0 | `12c9e2219aee52933fcd7d75dbd41884c0cd470144d7d3f89fb302f332c1f8d2` |
| `files/GeistMono-LICENSE.txt` | Its license | 1.900 | `geist-font/OFL.txt` in the same archive | `021caa749f89fecd7c2e40a50499de29e84d2bc19251659b47d499c2fbfffc17` |
| `files/IBMPlexMono-VF.ttf` | IBM Plex Mono (variable) | 1.000 | `fonts/complete/ttf/IBM Plex Mono Var-Roman.ttf` in `plex-mono-variable.zip`, https://github.com/IBM/plex/releases/tag/%40ibm%2Fplex-mono-variable%401.0.0 | `7e514ee3a359d82b2f572751dc2184f380a72160299c040b4c978a7093013743` |
| `files/IBMPlexMono-LICENSE.txt` | Its license | 1.000 | `fonts/complete/ttf/license.txt` in the same archive | `91c25c350d3cac39da2736d74f7ba37ef648f5237a4e330a240615bc8d8c4360` |
| `files/CommitMono-VF.ttf` | Commit Mono (variable) | 1.143 | `src/fonts/fontlab/CommitMonoV143-VF.ttf` at commit `d407cd2bf8e01ca1db70544052fbbb9606406c3b` of https://github.com/eigilnikolajsen/commit-mono (the release holds 400 and 700 alone) | `98de9a901163a769812c3cf2f1b86d63a98a9ced6720d747aa6652688407c34f` |
| `files/CommitMono-LICENSE.txt` | Its license | 1.143 | `CommitMono-1.143/license.txt` in `CommitMono-1.143.zip`, https://github.com/eigilnikolajsen/commit-mono/releases/tag/v1.143 | `2e2dc937707819086e7631d02e6183fbe52316a89da0a611d9b09d3be7d4bd72` |
| `files/MonaspaceNeon-VF.ttf` | Monaspace Neon (variable) | 1.400 | `Variable Fonts/Monaspace Neon/Monaspace Neon Var.ttf` in `monaspace-variable-v1.400.zip`, https://github.com/githubnext/monaspace/releases/tag/v1.400 | `e3cc8bf1c4a0384309d584c0dce9291166535066c538e60e2d5ac444b76fec4c` |
| `files/MonaspaceNeon-LICENSE.txt` | Its license | 1.400 | `LICENSE` at the tag v1.400 of https://github.com/githubnext/monaspace | `0e84e5f7dd6f05e74a00f2fb828ca43e489d954f5509ff0fa439ea18c0d35fe9` |
| `files/NotoSansMono-Regular.ttf` | Noto Sans Mono Regular (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-Regular.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `65b5e2b2c4a1fba9ae8be1f026cb35b03dcb8886d9b2a4147054fde12f7e767d` |
| `files/NotoSansMono-Medium.ttf` | Noto Sans Mono Medium (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-Medium.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `53e262499b3e6b4e7274dcc4840e9374c8d9c4a4fad48227a38d8cedd2e34c40` |
| `files/NotoSansMono-SemiBold.ttf` | Noto Sans Mono SemiBold (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-SemiBold.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `82e49094ec3a1a3c8fa0d730016f5f890384f6e164dd2cc84f39b30639bb6e8f` |
| `files/NotoSansMono-Bold.ttf` | Noto Sans Mono Bold (static) | 2.014 | `fonts/NotoSansMono/hinted/ttf/NotoSansMono-Bold.ttf` of https://github.com/notofonts/notofonts.github.io at tag `noto-monthly-release-2026.12.01` | `a21ea0ba6ea49fda7b34ca39a504b487f1130885d36e1a4f9f4255b3ba6994bc` |
| `files/NotoSansMono-LICENSE.txt` | Its license (SIL OFL 1.1) | 2.015 | `OFL.txt` in `NotoSansMono-v2.015.zip` | `cee9892f9f0cc8fe882c9e9537ee6a89621d86ee7ceaf70b02e2b2b1c25c061a` |
| `files/DejaVuSansMono.ttf` | DejaVu Sans Mono Book | 2.37 | `ttf/DejaVuSansMono.ttf` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `b4a6c3e4faab8773f4ff761d56451646409f29abedd68f05d38c2df667d3c582` |
| `files/DejaVuSansMono-Bold.ttf` | DejaVu Sans Mono Bold | 2.37 | `ttf/DejaVuSansMono-Bold.ttf` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `bce60f1b4421acd9ea51ba6623d7024ecbe6817a953e3654df62a5e6bdf8f769` |
| `files/DejaVuSansMono-LICENSE.txt` | Its license (not OFL: the Bitstream Vera terms) | 2.37 | `LICENSE` in `dejavu-fonts-ttf-2.37.zip`, https://github.com/dejavu-fonts/dejavu-fonts/releases/tag/version_2_37 | `7a083b136e64d064794c3419751e5c7dd10d2f64c108fe5ba161eae5e5958a93` |
| `files/OpenMono-Regular.ttf` | OpenMono Regular (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-Regular.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `bbda8a0991d8b6383c5c47dd4b77dbe7520bc8ccb4cf053958222bca2421be5b` |
| `files/OpenMono-Medium.ttf` | OpenMono Medium (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-Medium.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `43f30eaee7a72d2c09597b88f972914948f5fbbff12707eebc2e88856f5ae7b7` |
| `files/OpenMono-SemiBold.ttf` | OpenMono SemiBold (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-SemiBold.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `fed7594185931abb3428365ff8e4c95636adc9bfd5140ee6a50334d6081e4fc9` |
| `files/OpenMono-Bold.ttf` | OpenMono Bold (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-Bold.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `a7ac8e6efbd3b408a406336d73afa5a260c741aa21fa08662f2b0831a59e591c` |
| `files/OpenMono-Italic.ttf` | OpenMono Italic (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-Italic.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `d2f9daa213fea89c92ec07ed2f10f0e8068b513d13cf81e4bb491ff4e82aa0ed` |
| `files/OpenMono-BoldItalic.ttf` | OpenMono Bold Italic (static, normal width; T3022) | 1.002 | `OpenMono-1.002/ttf/OpenMono-BoldItalic.ttf` in `OpenMono-1.002.zip`, https://github.com/anomalyco/openmono/releases/download/v1.002/OpenMono-1.002.zip | `ddebd74b9c99a20850e70946af351c3b1d9da88f5a09da1773b0a6a33483ed37` |
| `files/OpenMono-LICENSE.txt` | Its license (SIL OFL 1.1, no reserved font name) | 1.002 | `OpenMono-1.002/OFL.txt` in the same archive | `1cd7104eb5b154ededc31554380a42d73aff422da1be1e726e3317581b6b4962` |

Noto Sans Mono 2.014 is the version the OS image has (freedesktop-sdk's `noto-fonts` at that tag), and DejaVu 2.37 is the image's too; both can move with the base. Google's newer variable release, 2.015 (`NotoSansMono-v2.015.zip`, `0ae8a469e7a4bcd2be9c340c3327c8caeb8455bc28d708a70ec3a7a824b8d455`), is not used here: it has two more characters (U+A7D2, U+A7D4).

Their archives: `OpenMono-1.002.zip` `2b07d38113893d8cac6398ab05d27f360ab505d0a413eb1834df0da3ded1613b`, `JetBrainsMono-2.304.zip` `6f6376c6ed2960ea8a963cd7387ec9d76e3f629125bc33d1fdcd7eb7012f7bbf`, `geist-font-v1.10.0.zip` `d1d0044f445342e257e83689207d38c0ebb027906b37f353d31ffb773af13232`, `plex-mono-variable.zip` `46bbde4aeab959180ebad197f5b841c6bb5c8070146ba02c31240556e1e0b40d`, `CommitMono-1.143.zip` `f7d1f26a7c7554800a996f76f5d706bf0648b936ca2a66b5bc4d46e3a2c49ed0`, `monaspace-variable-v1.400.zip` `b69a7f2a3c455c89dcb6cc23b61bb3fb8beecba728ccdebeccd80577e58de0c8`.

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
