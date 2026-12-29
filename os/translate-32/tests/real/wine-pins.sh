# The Flathub refs of the Wine trial, each at one commit (the commit is the checksum of all it holds), and
# the free Windows programs by their checksums. Sourced by wine.sh and read by guest.py.
REFS="
org.freedesktop.Platform//25.08 a567a7c84ac71e89f5a42ccfb49b9c9ba82290878b91f76de4d70206e55d283b
org.freedesktop.Platform.Compat.i386//25.08 b3a797bc825d1fbf678516503bdcc420679ef2afa5850a1c475913d8cebeb7f9
org.freedesktop.Platform.GL.default//25.08 fdb54f2fff4d67211d7cc02fb67e6c9c0279dddb4927d49593279e0d2e752f82
org.freedesktop.Platform.GL32.default//25.08 46d6ff7ce9f900205db074d87650c182669c08a01cc20250c971bebb65e1ba00
org.winehq.Wine//stable-25.08 a213c37af7f9a0f30be341c3e81817fc33f72c6e88f8ba2644bed8cba6582f7c
org.winehq.Wine.gecko//stable-25.08 33db3f7d57bddcfcefd5f7f5d1b7e2a356e73b0dd83e97d22f510c5e241e24b0
org.winehq.Wine.mono//stable-25.08 2c6f81c53d9b3db6d0e33272d5e123aeac5e557819255025733042e46085a633
"
# The Wine that Flathub gives when no branch is named: its newer way, with no 32-bit Linux libraries.
DEFAULT_REFS="
org.freedesktop.Platform//26.08 55c0997eecae4eeeb6701b6f95c830388eee17280bb4d9e48f5e50368200188b
org.winehq.Wine//stable 82a6a1842e16ce7cc4ccae15bcdc0759fc8fb19889479b59508897bd84cfe335
"
NPP_URL=https://github.com/notepad-plus-plus/notepad-plus-plus/releases/download/v8.9.9.1/npp.8.9.9.1.portable.zip
NPP_SHA256=7b48fceec762e80c2bc781a59739403f7af8b6136ed0ffc369a2680c535ab78a
ZIP7_URL=https://github.com/ip7z/7zip/releases/download/26.06/7z2606.exe
ZIP7_SHA256=5e38f80c3752de43887e7a99ad10668c14bf64dcc929a636510b54616ea7dec7
ZIP7R_URL=https://github.com/ip7z/7zip/releases/download/26.06/7zr.exe
ZIP7R_SHA256=e80db2dad715a6c5adabe292d31ed54e11f4e9b99ca349827b50573b175891bc
