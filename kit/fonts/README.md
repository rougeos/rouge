# Fonts

The framework's interface and code fonts, committed so that no build or check downloads them
(D97). The launcher (`packages/cli/node/launch.mjs`) passes them to every app through
`KIT_FONT_INTERFACE` and `KIT_FONT_CODE`; a missing file means a broken checkout.

| File | What | Version | From | SHA-256 |
| --- | --- | --- | --- | --- |
| `files/InterVariable.ttf` | Inter, the interface font (variable, upright) | Inter 4.1 | `InterVariable.ttf` in `Inter-4.1.zip`, https://github.com/rsms/inter/releases/tag/v4.1 | `4989b125924991b90d05b2d16e0e388c48f7d5bb8b30539bbf9c755278d0ccaf` |
| `files/InterVariable-Italic.ttf` | Inter, italic | Inter 4.1 | `InterVariable-Italic.ttf` in the same archive | `d6f1f6a172d9e588438db9f986fd5cfad7b30f644374080a8a9d4d91e344586f` |
| `files/Inter-LICENSE.txt` | Inter's licence | Inter 4.1 | `LICENSE.txt` in the same archive | `262481e844521b326f5ecd053e59b98c8b2da78c8ee1bdbb6e8174305e54935a` |
| `files/FiraCode-VF.ttf` | Fira Code, the code font (variable) | Fira Code 6.2 | `variable_ttf/FiraCode-VF.ttf` in `Fira_Code_v6.2.zip`, https://github.com/tonsky/FiraCode/releases/tag/6.2 | `04149681350f161aca538858b88d17443c586cacca83c165939a13423fe91a26` |
| `files/FiraCode-LICENSE.txt` | Fira Code's licence | Fira Code 6.2 | `LICENSE` at the tag 6.2 of https://github.com/tonsky/FiraCode | `1d41e10031ab125302780a05ec4c91d218e47db0c7e37cf315cce5e608cdc25c` |

The archives' own SHA-256: `Inter-4.1.zip`
`9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e`, `Fira_Code_v6.2.zip`
`0949915ba8eb24d89fd93d10a7ff623f42830d7c5ffc3ecbf960e4ecad3e3e79`.

Both fonts are under the SIL Open Font License 1.1, whose text is beside them in `files/`.

To update one: replace the file (and its licence text if it changed) with the new release's,
write its version, source and SHA-256 here, and commit both in one commit. Every picture the
checks compare may change with it.
