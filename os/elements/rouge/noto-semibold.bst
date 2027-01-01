# SemiBold (600), the design's weight, of the Noto sans families (task T374;
# os/docs/fonts.md). freedesktop-sdk's components/noto-fonts.bst leaves out
# every `Semi` file, so a script's 600 was drawn as its Bold. This installs
# the SemiBold of each sans family (NotoSans*, NotoKufi*) that noto-fonts
# gives in Regular and Bold, and nothing else: no serif, no italic, no other
# weight, no CJK (which has no static SemiBold).
#
# Three families keep Bold for 600 (T2942): the release's SemiBold of Gunjala
# Gondi, New Tai Lue and Sora Sompeng names itself a family of its own, in
# Regular or Bold, so nothing that asks for the family's 600 would get it. The
# first two are spelled Semibold and not found below; the third is left out.
#
# The source is noto-fonts' own, the same release by the same ref, so it also
# comes from freedesktop-sdk's source cache: move the two together. The
# count below stops the build when the families change.
#
# Under the SIL Open Font License 1.1; its text is installed.
kind: manual

sources:
- kind: git_repo
  url: github:notofonts/notofonts.github.io.git
  track: noto-monthly-release-*
  ref: noto-monthly-release-2026.12.01-0-g7a35fe3411ec512a8a0ed9f9e7ace74a24ea3444

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
# What says which families the image carries.
- freedesktop-sdk.bst:components/noto-fonts.bst

variables:
  strip-binaries: ''
  fontdir: '%{datadir}/fonts/noto'
  licensedir: '%{datadir}/licenses/rouge-noto-semibold'

config:
  install-commands:
  - |
    set -eu
    n=0
    for regular in "%{fontdir}"/NotoSans*-Regular.ttf "%{fontdir}"/NotoKufi*-Regular.ttf; do
      family="${regular##*/}"
      family="${family%-Regular.ttf}"
      # A UI family's files are in another family's folder.
      set -- fonts/*/hinted/ttf/"${family}-SemiBold.ttf"
      case "${family}" in NotoSansSoraSompeng) set -- "" ;; esac
      if [ -f "%{fontdir}/${family}-Bold.ttf" ] && [ -f "$1" ]; then
        install -Dm644 -t "%{install-root}%{fontdir}" "$1"
        n=$((n + 1))
      else
        echo "no SemiBold taken for ${family}"
      fi
    done
    echo "SemiBold files: ${n}"
    test "${n}" -eq 51

  - install -Dm644 LICENSE "%{install-root}%{licensedir}/LICENSE"
  - install -Dm644 fonts/LICENSE "%{install-root}%{licensedir}/OFL.txt"
