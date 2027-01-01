# The kinds of file that no app opens by a click (task T576;
# os/docs/desktop-entries.md; the design: kit/docs/proposals/default-apps.md,
# "What no app opens by a click").
#
#   /usr/share/applications/rouge-not-opened.desktop   the refusing entry
#   /usr/libexec/rouge/not-opened                      its program: says so on
#                                                      its error output, ends 0
#   /usr/share/applications/mimeapps.list              the image's defaults:
#                                                      the kinds it stands for,
#                                                      and Files for folders
#                                                      where Files is installed,
#                                                      Preview for pictures and
#                                                      PDFs where it is
#
#   /usr/share/mime/packages/00-rouge-text-first.xml   text/plain as the first parent of
#                                                      the text kinds below programs
#   /usr/share/rouge/default-apps/text-kinds.list      the same kinds, one a line
#
# The last three are not files of this element: an integration command writes them
# when the image is composed. Only there is the MIME database whole: it is
# made by shared-mime-info's own integration command from every package of
# the image, those of elements built after this one included, and only there
# is it known whether the image carries Files. Integration commands run in
# the order of the dependencies, over a root where every file of the image is
# already in place, so the dependency on shared-mime-info puts this one after
# it. The tool is removed by the same command: it is not in the image.
# License texts: none. Only our own files (GPL-3.0-only): that text is in the image with rouge/memory-guard.bst.
kind: manual

sources:
- kind: local
  path: files/not-opened
- kind: local
  path: tools/not-opened-kinds

build-depends:
- freedesktop-sdk.bst:public-stacks/runtime-gnu.bst
- freedesktop-sdk.bst:components/desktop-file-utils.bst

depends:
- freedesktop-sdk.bst:components/shared-mime-info.bst
- freedesktop-sdk.bst:components/python3.bst

variables:
  strip-binaries: ''
  tool: '%{prefix}/libexec/rouge/not-opened-kinds'

config:
  build-commands:
  - desktop-file-validate rouge-not-opened.desktop

  install-commands:
  - install -Dm644 rouge-not-opened.desktop "%{install-root}%{datadir}/applications/rouge-not-opened.desktop"
  - install -Dm755 not-opened "%{install-root}%{prefix}/libexec/rouge/not-opened"
  - install -Dm755 not-opened-kinds "%{install-root}%{tool}"

public:
  bst:
    integration-commands:
    - |
      set -e
      python3 -I -B "%{tool}" write-text
      PKGSYSTEM_ENABLE_FSYNC=0 update-mime-database "%{datadir}/mime"
      python3 -I -B "%{tool}" write
      rm "%{tool}"
